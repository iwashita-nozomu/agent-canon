// @dependency-start
// contract implementation
// responsibility Rejects mechanically regenerated reports in the source tree.
// upstream design ../../../../../agents/canonical/ARTIFACT_PLACEMENT.md generated artifact placement policy
// upstream design ../../../../../templates/agents/closeout_gate.md closeout evidence template
// upstream design ../../../../../tools/README.md native tool index
// upstream design ../../../../../documents/tools/README.md public tool index
// upstream design ../../../../../tools/catalog.yaml existing generated artifact guard entry
// downstream implementation main.rs routes the generated-artifact-guard CLI
// downstream implementation ../../../../validation/ci/checks/check_agent_canon_pr.sh runs the guard for PR checks
// downstream implementation ../tests/generated_artifact_guard_native.rs verifies the frozen CLI oracle
// downstream implementation ../tests/generated_artifact_guard_native.rs checks the frozen Python CLI oracle
// @dependency-end

use std::collections::HashMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const GENERATED_ARTIFACT_GUARD_SELECTOR: &str = "generated-artifact-guard";

const GENERATED_ARTIFACT_GUARD_DESCRIPTION: &str =
    "Fail when mechanically regenerated report artifacts remain in the tree.";
const GENERATED_ARTIFACT_GUARD_NEXT: &[u8] = b"delete_regeneratable_report_outputs_or_write_durable_evidence_to_documents_agents_notes_with_dependency_manifest";
const GENERATED_ARTIFACT_ROOTS: &[&[u8]] = &[
    b"reports/agent-eval-runs",
    b"reports/agent-improvement-guide",
    b"reports/agent-runtime-dashboard",
    b"reports/dependency-review",
    b"reports/hooks",
    b"reports/.cache",
];
const GENERATED_ARTIFACT_FILE_SUFFIXES: [&[u8]; 3] = [b".json", b".patch", b".txt"];

fn is_unambiguous_long_option_prefix(argument: &str, option: &str) -> bool {
    argument.len() > 2 && option.starts_with(argument)
}

#[derive(Clone, Copy)]
enum GeneratedArtifactState {
    Tracked,
    Untracked,
    Ignored,
}

impl GeneratedArtifactState {
    fn as_bytes(self) -> &'static [u8] {
        match self {
            Self::Tracked => b"tracked",
            Self::Untracked => b"untracked",
            Self::Ignored => b"ignored",
        }
    }
}

struct GeneratedArtifactBlocker {
    path: Vec<u8>,
    state: GeneratedArtifactState,
}

fn git_report_paths(root: &Path, options: &[&str]) -> io::Result<Vec<Vec<u8>>> {
    let output = Command::new("git")
        .arg("ls-files")
        .args(options)
        .arg("-z")
        .arg("--")
        .arg("reports")
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(<[u8]>::to_vec)
        .collect())
}

fn normalized_git_path(path: &[u8]) -> Vec<u8> {
    let replaced = path
        .iter()
        .map(|byte| if *byte == b'\\' { b'/' } else { *byte })
        .collect::<Vec<_>>();
    let start = replaced
        .iter()
        .position(|byte| *byte != b'/')
        .unwrap_or(replaced.len());
    let end = replaced
        .iter()
        .rposition(|byte| *byte != b'/')
        .map_or(start, |index| index + 1);
    replaced[start..end].to_vec()
}

fn pure_posix_path(path: &[u8]) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(path.len());
    for component in path.split(|byte| *byte == b'/') {
        if component.is_empty() || component == b"." {
            continue;
        }
        if !normalized.is_empty() {
            normalized.push(b'/');
        }
        normalized.extend_from_slice(component);
    }
    normalized
}

fn is_mechanically_regenerated_report_path_bytes(path: &[u8]) -> bool {
    let normalized = normalized_git_path(path);
    let candidate = pure_posix_path(&normalized);
    if GENERATED_ARTIFACT_ROOTS.iter().any(|root| {
        candidate.as_slice() == *root
            || candidate
                .as_slice()
                .strip_prefix(*root)
                .is_some_and(|tail| tail.starts_with(b"/"))
    }) {
        return true;
    }

    let Some(filename) = normalized.strip_prefix(b"reports/") else {
        return false;
    };
    if filename.is_empty() || filename.contains(&b'/') {
        return false;
    }
    let filename = filename.strip_suffix(b"\n").unwrap_or(filename);
    GENERATED_ARTIFACT_FILE_SUFFIXES
        .iter()
        .any(|suffix| filename.len() > suffix.len() && filename.ends_with(suffix))
}

fn python_surrogateescape_sort_key(path: &[u8]) -> Vec<u32> {
    let mut key = Vec::new();
    let mut remaining = path;
    while !remaining.is_empty() {
        match std::str::from_utf8(remaining) {
            Ok(text) => {
                key.extend(text.chars().map(u32::from));
                break;
            }
            Err(error) => {
                let valid = &remaining[..error.valid_up_to()];
                key.extend(
                    std::str::from_utf8(valid)
                        .expect("valid UTF-8 prefix")
                        .chars()
                        .map(u32::from),
                );
                let invalid_length = error
                    .error_len()
                    .unwrap_or(remaining.len() - error.valid_up_to());
                let invalid = &remaining[error.valid_up_to()..error.valid_up_to() + invalid_length];
                key.extend(invalid.iter().map(|byte| {
                    if *byte >= 0x80 {
                        0xdc00 + u32::from(*byte)
                    } else {
                        u32::from(*byte)
                    }
                }));
                remaining = &remaining[error.valid_up_to() + invalid_length..];
            }
        }
    }
    key
}

fn generated_artifact_blockers(root: &Path) -> io::Result<Vec<GeneratedArtifactBlocker>> {
    let mut states = HashMap::<Vec<u8>, GeneratedArtifactState>::new();
    for path in git_report_paths(root, &[])? {
        if is_mechanically_regenerated_report_path_bytes(&path) {
            states.insert(path, GeneratedArtifactState::Tracked);
        }
    }
    for path in git_report_paths(root, &["--others", "--exclude-standard"])? {
        if is_mechanically_regenerated_report_path_bytes(&path) {
            states
                .entry(path)
                .or_insert(GeneratedArtifactState::Untracked);
        }
    }
    for path in git_report_paths(root, &["--others", "--ignored", "--exclude-standard"])? {
        if is_mechanically_regenerated_report_path_bytes(&path) {
            states
                .entry(path)
                .or_insert(GeneratedArtifactState::Ignored);
        }
    }

    let mut blockers = states
        .into_iter()
        .map(|(path, state)| GeneratedArtifactBlocker { path, state })
        .collect::<Vec<_>>();
    blockers.sort_by_cached_key(|blocker| python_surrogateescape_sort_key(&blocker.path));
    Ok(blockers)
}

fn generated_artifact_guard_usage() -> &'static [u8] {
    b"usage: agent-canon generated-artifact-guard [-h] [--root ROOT]\n"
}

fn generated_artifact_guard_help() -> Vec<u8> {
    let mut output = generated_artifact_guard_usage().to_vec();
    output.extend_from_slice(
        format!(
            "\n{}\n\noptions:\n  -h, --help   show this help message and exit\n  --root ROOT  Repository root to inspect. Defaults to the current directory.\n",
            GENERATED_ARTIFACT_GUARD_DESCRIPTION
        )
        .as_bytes(),
    );
    output
}

fn write_generated_artifact_argument_error(detail: &str) -> i32 {
    let mut stderr = io::stderr().lock();
    let _ = stderr.write_all(generated_artifact_guard_usage());
    let _ = writeln!(
        stderr,
        "agent-canon generated-artifact-guard: error: {detail}"
    );
    2
}

fn write_generated_artifact_guard(blockers: &[GeneratedArtifactBlocker]) -> io::Result<()> {
    let mut output = io::stdout().lock();
    output.write_all(if blockers.is_empty() {
        b"GENERATED_ARTIFACT_GUARD=pass\n"
    } else {
        b"GENERATED_ARTIFACT_GUARD=fail\n"
    })?;
    output.write_all(b"GENERATED_ARTIFACT_BLOCKERS=")?;
    if blockers.is_empty() {
        output.write_all(b"none")?;
    } else {
        for (index, blocker) in blockers.iter().enumerate() {
            if index > 0 {
                output.write_all(b"|")?;
            }
            output.write_all(b"generated_report_artifact_")?;
            output.write_all(blocker.state.as_bytes())?;
            output.write_all(b"_left_in_tree:")?;
            output.write_all(&blocker.path)?;
        }
    }
    output.write_all(b"\n")?;
    if !blockers.is_empty() {
        output.write_all(b"GENERATED_ARTIFACT_NEXT=")?;
        output.write_all(GENERATED_ARTIFACT_GUARD_NEXT)?;
        output.write_all(b"\n")?;
    }
    output.flush()
}

pub fn run_generated_artifact_guard(args: &[String]) -> i32 {
    let mut root = None;
    let mut unrecognized = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let argument = args[index].as_str();
        let (option, inline_value) = argument
            .split_once('=')
            .map_or((argument, None), |(option, value)| (option, Some(value)));
        if argument == "-h"
            || (inline_value.is_none() && is_unambiguous_long_option_prefix(option, "--help"))
        {
            let _ = io::stdout()
                .lock()
                .write_all(&generated_artifact_guard_help());
            return 0;
        }
        if is_unambiguous_long_option_prefix(option, "--root") {
            if let Some(value) = inline_value {
                root = Some(PathBuf::from(if value.is_empty() { "." } else { value }));
                index += 1;
                continue;
            }
            let Some(value) = args.get(index + 1) else {
                return write_generated_artifact_argument_error(
                    "argument --root: expected one argument",
                );
            };
            if value.starts_with('-') && value != "-" {
                return write_generated_artifact_argument_error(
                    "argument --root: expected one argument",
                );
            }
            root = Some(PathBuf::from(if value.is_empty() {
                "."
            } else {
                value.as_str()
            }));
            index += 2;
            continue;
        }
        unrecognized.push(argument);
        index += 1;
    }
    if !unrecognized.is_empty() {
        return write_generated_artifact_argument_error(&format!(
            "unrecognized arguments: {}",
            unrecognized.join(" ")
        ));
    }

    let root = match root {
        Some(root) => root,
        None => match std::env::current_dir() {
            Ok(root) => root,
            Err(error) => {
                eprintln!("agent-canon generated-artifact-guard: {error}");
                return 1;
            }
        },
    };
    let blockers = match generated_artifact_blockers(&root) {
        Ok(blockers) => blockers,
        Err(error) => {
            eprintln!("agent-canon generated-artifact-guard: failed to run git ls-files: {error}");
            return 1;
        }
    };
    if let Err(error) = write_generated_artifact_guard(&blockers) {
        eprintln!("agent-canon generated-artifact-guard: failed to write output: {error}");
        return 1;
    }
    if blockers.is_empty() {
        0
    } else {
        1
    }
}
