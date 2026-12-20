// @dependency-start
// contract implementation
// responsibility Classifies changed paths into runtime risk profiles and build or Markdown guidance.
// upstream design ../../../../../documents/runtime/runtime-profiles-and-check-matrix.md profile-based validation routing
// upstream design ../../../../../documents/design/responsibility-rationale.md evidence-triggered validation selection
// upstream design ../../../../../agents/TASK_WORKFLOWS.md risk-scaled workflow families
// upstream implementation python_text.rs shares Python-compatible path-file line splitting
// downstream design ../../../../../documents/tools/classify_path_risk.md path-risk classification usage
// downstream implementation ../../../../../tests/agent_tools/test_classify_path_risk.py native selector behavior oracles
// @dependency-end
//! Classify changed paths into AgentCanon risk profiles and build or formatting units.

use crate::python_text::{python_splitlines, python_strip};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PathRisk {
    pub profile: &'static str,
    pub reason: &'static str,
    pub checks: &'static [&'static str],
}

pub const STATIC_GATE_UNITS: &[&str] = &["markdown", "build"];
const DOC_SUFFIXES: &[&str] = &[".md"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Text,
    Json,
    GithubOutput,
}

#[derive(Debug)]
struct Arguments {
    paths: Vec<String>,
    paths_file: Option<PathBuf>,
    format: OutputFormat,
    full_confidence: bool,
}

/// Collect, trim, prefix-normalize, and stably deduplicate changed paths.
pub fn normalize_paths(
    paths: Vec<String>,
    paths_file: Option<&Path>,
) -> Result<Vec<String>, std::io::Error> {
    let mut collected = paths;
    if let Some(path) = paths_file.filter(|path| !path.as_os_str().is_empty()) {
        let contents = fs::read_to_string(path)?;
        collected.extend(python_splitlines(&contents).into_iter().map(str::to_owned));
    }
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for raw_path in collected {
        let trimmed = python_strip(&raw_path);
        let path = trimmed.strip_prefix("./").unwrap_or(trimmed);
        if !path.is_empty() && seen.insert(path.to_owned()) {
            normalized.push(path.to_owned());
        }
    }
    Ok(normalized)
}

fn path_suffix(path: &str) -> &str {
    let name = Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    match name.rfind('.') {
        Some(index) if index > 0 => &name[index..],
        _ => "",
    }
}

fn has_suffix(path: &str, suffixes: &[&str]) -> bool {
    suffixes.contains(&path_suffix(path))
}

/// Keep the CLI advisory. CI owns execution and tool selection.
pub fn classify(paths: &[String]) -> Vec<PathRisk> {
    let mut active = Vec::new();
    if paths.iter().any(|path| has_suffix(path, DOC_SUFFIXES)) {
        active.push(PathRisk {
            profile: "docs-only-or-docs-impact",
            reason: "markdown_changed",
            checks: &["markdownlint-cli2"],
        });
    }
    if paths.iter().any(|path| !has_suffix(path, DOC_SUFFIXES)) {
        active.push(PathRisk {
            profile: "tool-runtime",
            reason: "non_markdown_changed",
            checks: &["build and load the tools"],
        });
    }
    active
}

pub fn select_static_gate_units(paths: &[String], full_confidence: bool) -> Vec<&'static str> {
    if full_confidence {
        return STATIC_GATE_UNITS.to_vec();
    }
    classify(paths)
        .iter()
        .map(|risk| {
            if risk.profile == "tool-runtime" {
                "build"
            } else {
                "markdown"
            }
        })
        .collect()
}
/// Render the stable human-readable classifier output.
pub fn render_text(paths: &[String], risks: &[PathRisk], units: &[&str]) -> String {
    let mut lines = vec![
        format!("PATH_RISK_INPUT_COUNT={}", paths.len()),
        format!(
            "PATH_RISK_ACTIVE_PROFILES={}",
            risks
                .iter()
                .map(|risk| risk.profile)
                .collect::<Vec<_>>()
                .join(",")
        ),
        format!("STATIC_GATE_UNITS={}", units.join(",")),
    ];
    for risk in risks {
        lines.push(format!(
            "PATH_RISK_PROFILE={} reason={}",
            risk.profile, risk.reason
        ));
        lines.extend(
            risk.checks
                .iter()
                .map(|check| format!("PATH_RISK_CHECK={}:{}", risk.profile, check)),
        );
    }
    lines.join("\n") + "\n"
}

/// Render stable GitHub Actions outputs from the canonical unit selection.
pub fn render_github_output(paths: &[String], units: &[&str]) -> Result<String, serde_json::Error> {
    let selected: HashSet<&str> = units.iter().copied().collect();
    let docs_paths = paths
        .iter()
        .filter(|path| has_suffix(path, DOC_SUFFIXES))
        .collect::<Vec<_>>();
    let docs_paths_json = render_json_string_array(&docs_paths)?;
    let mut lines = vec![
        format!("units={}", units.join(",")),
        format!("input_count={}", paths.len()),
        format!("docs_paths={docs_paths_json}"),
    ];
    lines.extend(STATIC_GATE_UNITS.iter().map(|unit| {
        let key = unit.replace('-', "_");
        format!("{key}={}", selected.contains(*unit))
    }));
    Ok(lines.join("\n") + "\n")
}

pub fn run(args: &[String]) -> i32 {
    let arguments = match parse_args(args) {
        Ok(Some(arguments)) => arguments,
        Ok(None) => {
            println!("{}", help_text());
            return 0;
        }
        Err(error) => return argument_error(&error),
    };
    let paths = match normalize_paths(arguments.paths, arguments.paths_file.as_deref()) {
        Ok(paths) => paths,
        Err(error) => {
            eprintln!("PATH_RISK_ERROR=paths_file_read_failed:{error}");
            return 1;
        }
    };
    let units = select_static_gate_units(&paths, arguments.full_confidence);
    let output = match arguments.format {
        OutputFormat::Text => Ok(render_text(&paths, &classify(&paths), &units)),
        OutputFormat::Json => render_json(&paths, &classify(&paths), &units),
        OutputFormat::GithubOutput => render_github_output(&paths, &units),
    };
    match output {
        Ok(output) => {
            print!("{output}");
            if !output.ends_with('\n') {
                println!();
            }
            0
        }
        Err(error) => {
            eprintln!("PATH_RISK_ERROR=serialization_failed:{error}");
            1
        }
    }
}

fn render_json(
    paths: &[String],
    risks: &[PathRisk],
    units: &[&str],
) -> Result<String, serde_json::Error> {
    let risks = risks
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<Value>, _>>()?;
    let output = serde_json::json!({
        "paths": paths,
        "risks": risks,
        "units": units,
    });
    json_ensure_ascii(&serde_json::to_string_pretty(&output)?)
}

fn render_json_string_array(values: &[&String]) -> Result<String, serde_json::Error> {
    json_ensure_ascii(&serde_json::to_string(values)?)
}

pub(crate) fn json_ensure_ascii(serialized: &str) -> Result<String, serde_json::Error> {
    let mut output = String::with_capacity(serialized.len());
    for character in serialized.chars() {
        if character.is_ascii() {
            output.push(character);
            continue;
        }
        let codepoint = character as u32;
        if codepoint <= 0xffff {
            write!(output, "\\u{codepoint:04x}").expect("write JSON escape to String");
        } else {
            let supplementary = codepoint - 0x1_0000;
            let high = 0xd800 + (supplementary >> 10);
            let low = 0xdc00 + (supplementary & 0x3ff);
            write!(output, "\\u{high:04x}\\u{low:04x}")
                .expect("write JSON surrogate pair to String");
        }
    }
    Ok(output)
}

fn parse_args(args: &[String]) -> Result<Option<Arguments>, String> {
    let mut paths = Vec::new();
    let mut paths_file = None;
    let mut format = OutputFormat::Text;
    let mut full_confidence = false;
    let mut unknown: Vec<String> = Vec::new();
    let mut index = 0;
    let mut positional_only = false;
    while index < args.len() {
        let argument = &args[index];
        if !positional_only && matches!(argument.as_str(), "-h" | "--help") {
            return Ok(None);
        }
        if !positional_only && argument == "--" {
            positional_only = true;
            index += 1;
            continue;
        }
        if !positional_only && argument == "--full-confidence" {
            full_confidence = true;
            index += 1;
            continue;
        }
        if !positional_only && argument.starts_with('-') {
            let (name, inline_value) = argument
                .split_once('=')
                .map_or((argument.as_str(), None), |(name, value)| {
                    (name, Some(value))
                });
            if matches!(name, "--path" | "--paths-file" | "--format") {
                let value = match inline_value {
                    Some(value) => value.to_owned(),
                    None => {
                        let next = args
                            .get(index + 1)
                            .ok_or_else(|| format!("argument {name}: expected one argument"))?;
                        if next.starts_with('-') && next != "-" {
                            return Err(format!("argument {name}: expected one argument"));
                        }
                        index += 1;
                        next.to_owned()
                    }
                };
                match name {
                    "--path" => paths.push(value),
                    "--paths-file" => paths_file = Some(PathBuf::from(value)),
                    "--format" => {
                        format = match value.as_str() {
                            "text" => OutputFormat::Text,
                            "json" => OutputFormat::Json,
                            "github-output" => OutputFormat::GithubOutput,
                            _ => {
                                return Err(format!(
                                    "argument --format: invalid choice: '{value}' (choose from 'text', 'json', 'github-output')"
                                ));
                            }
                        };
                    }
                    _ => unreachable!(),
                }
            } else {
                unknown.push(argument.clone());
            }
        } else {
            unknown.push(argument.clone());
        }
        index += 1;
    }
    if !unknown.is_empty() {
        return Err(format!("unrecognized arguments: {}", unknown.join(" ")));
    }
    Ok(Some(Arguments {
        paths,
        paths_file,
        format,
        full_confidence,
    }))
}

fn argument_error(message: &str) -> i32 {
    eprintln!("usage: agent-canon classify-path-risk [-h] [options]");
    eprintln!("agent-canon classify-path-risk: error: {message}");
    2
}

fn help_text() -> &'static str {
    "usage: agent-canon classify-path-risk [-h] [options]\n\nClassify changed paths into AgentCanon risk profiles and build or formatting units.\n\noptions:\n  -h, --help            show this help message and exit\n  --path PATH           changed path; repeatable\n  --paths-file PATHS_FILE\n                        newline-delimited changed paths\n  --format {text,json,github-output}\n  --full-confidence\n"
}
