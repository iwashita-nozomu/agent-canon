// @dependency-start
// contract implementation
// responsibility Produces the retained route-golden artifact.
// upstream design ../../../../../documents/design/skill-runtime-shim-materialization.md owns route compatibility contract
// upstream implementation ./workflow_selection_eval.rs owns the frozen 525-case manifest loader
// upstream implementation ./catalog/skill_routes.rs owns native public-skill routing decisions
// upstream implementation ./runtime_boundary.rs owns external report output
// downstream implementation ../../../../../tests/agent_tools/test_skill_shim_evaluation.py exercises the native route-golden CLI
// @dependency-end

use crate::catalog::skill_routes::{decide_task_route_skills, load_skill_route_rules};
use crate::python_cli_options::{resolve_long_option_prefix, LongOptionError};
use crate::runtime_boundary::RuntimeArtifactBoundary;
use crate::workflow_selection_eval;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SELECTOR: &str = "skill-shim-evaluation";
const ROUTE_SCHEMA: &str = "agent_canon.route.skill_route.v1";
const ROUTE_GOLDEN_SCHEMA: &str = "agent_canon.route_golden";
#[derive(Clone, Debug)]
struct Options {
    root: PathBuf,
    manifest: PathBuf,
    output: PathBuf,
    runtime_root: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EvalOption {
    Help,
    Root,
    Manifest,
    Output,
    RuntimeRoot,
}

const EVAL_OPTIONS: &[(&str, EvalOption)] = &[
    ("--help", EvalOption::Help),
    ("--root", EvalOption::Root),
    ("--manifest", EvalOption::Manifest),
    ("--output", EvalOption::Output),
    ("--runtime-root", EvalOption::RuntimeRoot),
];

const EVAL_USAGE: &str = "usage: agent-canon skill-shim-evaluation route-golden [options]";

#[derive(Clone, Debug, Serialize)]
struct RouteFailure {
    code: String,
    class: String,
    exit_code: i32,
    stderr_sha256: String,
}

#[derive(Clone, Debug, Serialize)]
struct RouteInvocation {
    cli: String,
    mode: String,
    format: String,
}

#[derive(Clone, Debug, Serialize)]
struct RouteGoldenRow {
    schema: String,
    case_id: String,
    prompt_sha256: String,
    invocation: RouteInvocation,
    status: String,
    normalized_route_json_digest: String,
    route: Value,
    failure: RouteFailure,
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn canonical_json(value: &Value) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(|error| format!("canonical_json_invalid:{error}"))
}

fn runtime_boundary(
    root: &Path,
    runtime_root: Option<&Path>,
) -> Result<RuntimeArtifactBoundary, String> {
    RuntimeArtifactBoundary::for_source(root, runtime_root, true)
        .map_err(|error| format!("runtime_artifact_boundary:{error}"))
}

fn write_runtime(
    boundary: &RuntimeArtifactBoundary,
    path: &Path,
    bytes: &[u8],
    purpose: &str,
) -> Result<(), String> {
    boundary
        .atomic_write_bytes(path, bytes, 0o600)
        .map(|_| ())
        .map_err(|error| format!("{purpose}:{error}"))
}

fn empty_route(mode: &str) -> Value {
    json!({
        "schema": ROUTE_SCHEMA,
        "route": "",
        "mode": mode,
        "skills": [],
        "active_skills": [],
        "deferred_skills": [],
        "matched_skills": [],
        "related_skill_candidates": [],
        "related_skills": {},
        "reasons": [],
        "evidence": "",
    })
}

fn normalize_route_result(
    return_code: i32,
    stdout: &[u8],
    stderr: &[u8],
    mode: &str,
) -> Result<(String, Value, RouteFailure), String> {
    let stderr_text = String::from_utf8_lossy(stderr);
    if return_code == 0 {
        let route: Value = serde_json::from_slice(stdout)
            .map_err(|_| "UNMAPPED_ROUTE_FAILURE:invalid_success_json".to_owned())?;
        if !route.is_object() || route.get("schema").and_then(Value::as_str) != Some(ROUTE_SCHEMA) {
            return Err("UNMAPPED_ROUTE_FAILURE:invalid_success_schema".to_owned());
        }
        if !stderr.is_empty() {
            return Err("UNMAPPED_ROUTE_FAILURE:success_stderr".to_owned());
        }
        return Ok((
            "pass".to_owned(),
            route,
            RouteFailure {
                code: "none".to_owned(),
                class: "none".to_owned(),
                exit_code: 0,
                stderr_sha256: sha256(&[]),
            },
        ));
    }
    let non_empty = stderr_text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    let (code, failure_class) = if return_code == 2
        && non_empty
            .first()
            .is_some_and(|line| line.starts_with("usage:"))
        && non_empty
            .iter()
            .any(|line| line.starts_with("error:") || line.contains(" error:"))
    {
        ("ARGUMENT_ERROR".to_owned(), "argument".to_owned())
    } else if return_code == 2 {
        if non_empty
            .iter()
            .any(|line| line.starts_with("ROUTE_SOURCE_ROOT_FAILURE="))
        {
            (
                "ROUTE_SOURCE_ROOT_FAILURE".to_owned(),
                "source_root".to_owned(),
            )
        } else if non_empty
            .iter()
            .any(|line| line.starts_with("SKILL_ROUTER_ERROR="))
        {
            ("SKILL_ROUTER_ERROR".to_owned(), "runtime".to_owned())
        } else {
            return Err("UNMAPPED_ROUTE_FAILURE:unknown_exit_2".to_owned());
        }
    } else {
        return Err(format!("UNMAPPED_ROUTE_FAILURE:exit_{return_code}"));
    };
    Ok((
        "fail".to_owned(),
        empty_route(mode),
        RouteFailure {
            code,
            class: failure_class,
            exit_code: return_code,
            stderr_sha256: sha256(stderr),
        },
    ))
}

fn failure_stderr(prefix: &str, detail: &str) -> Vec<u8> {
    format!("{prefix}={detail}\n").into_bytes()
}

fn route_golden(
    root: &Path,
    manifest: &Path,
    output: &Path,
    runtime_root: Option<&Path>,
) -> Result<Value, String> {
    let manifest_data =
        workflow_selection_eval::manifest_json(manifest).map_err(|error| error.to_string())?;
    if manifest_data
        .get("expected_case_count")
        .and_then(Value::as_u64)
        != Some(525)
        || manifest_data
            .get("expected_generated_case_count")
            .and_then(Value::as_u64)
            != Some(525)
    {
        return Err("route_manifest_count_mismatch".to_owned());
    }
    let cases = manifest_data
        .get("cases")
        .and_then(Value::as_array)
        .ok_or_else(|| "route_case_count_mismatch".to_owned())?;
    if cases.len() != 525 {
        return Err("route_case_count_mismatch".to_owned());
    }
    let boundary = runtime_boundary(root, runtime_root)?;
    let environment = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect::<BTreeMap<_, _>>();
    let source_roots = crate::agent_canon_source_root::resolve_source_roots(root, &environment);
    let route_rules = source_roots
        .as_ref()
        .map_err(|error| format!("ROUTE_SOURCE_ROOT_FAILURE={}:{}", error.code, error.detail))
        .and_then(|roots| {
            load_skill_route_rules(&roots.source_root)
                .map_err(|error| format!("SKILL_ROUTER_ERROR={error}"))
        });
    let mut rows = Vec::with_capacity(cases.len());
    for case in cases {
        let case_id = case
            .get("case_id")
            .and_then(Value::as_str)
            .ok_or_else(|| "route_case_id_invalid".to_owned())?;
        let prompt = case
            .get("prompt")
            .and_then(Value::as_str)
            .ok_or_else(|| "route_prompt_invalid".to_owned())?;
        let prompt_sha256 = sha256(prompt.as_bytes());
        let route_result = match &route_rules {
            Ok(rules) => match decide_task_route_skills(prompt, "repo-changing", rules) {
                Ok(route) => normalize_route_result(
                    0,
                    &serde_json::to_vec(&route).map_err(|error| error.to_string())?,
                    &[],
                    "repo-changing",
                ),
                Err(error) => normalize_route_result(
                    2,
                    &[],
                    &failure_stderr("SKILL_ROUTER_ERROR", &error),
                    "repo-changing",
                ),
            },
            Err(error) if error.starts_with("ROUTE_SOURCE_ROOT_FAILURE=") => {
                normalize_route_result(2, &[], format!("{error}\n").as_bytes(), "repo-changing")
            }
            Err(error) => normalize_route_result(
                2,
                &[],
                &failure_stderr("SKILL_ROUTER_ERROR", error),
                "repo-changing",
            ),
        }?;
        let (status, route, failure) = route_result;
        let normalized_route_json_digest = sha256(&canonical_json(&route)?);
        rows.push(RouteGoldenRow {
            schema: ROUTE_SCHEMA.to_owned(),
            case_id: case_id.to_owned(),
            prompt_sha256,
            invocation: RouteInvocation {
                cli: "tools/bin/agent-canon route".to_owned(),
                mode: "repo-changing".to_owned(),
                format: "json".to_owned(),
            },
            status,
            normalized_route_json_digest,
            route,
            failure,
        });
    }
    let payload = json!({
        "schema": ROUTE_GOLDEN_SCHEMA,
        "version": 1,
        "case_count": rows.len(),
        "cases": rows,
    });
    let mut encoded = serde_json::to_vec_pretty(&payload).map_err(|error| error.to_string())?;
    encoded.push(b'\n');
    write_runtime(&boundary, output, &encoded, "skill-shim-route-golden")?;
    Ok(payload)
}

pub fn run(args: &[String]) -> i32 {
    let options = match parse_args(args) {
        Ok(None) => {
            println!("{EVAL_USAGE}");
            return 0;
        }
        Ok(Some(options)) => options,
        Err(error) => {
            eprintln!("{EVAL_USAGE}");
            eprintln!("agent-canon {SELECTOR}: error: {error}");
            return 2;
        }
    };
    let result = route_golden(
        &options.root,
        &options.manifest,
        &options.output,
        options.runtime_root.as_deref(),
    );
    match result {
        Ok(payload) => {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "status": "pass",
                    "schema": payload.get("schema").cloned().unwrap_or(Value::Null),
                }))
                .unwrap_or_else(|_| "{}".to_owned())
            );
            0
        }
        Err(error) => {
            println!("SKILL_SHIM_EVALUATION_FAILURE={error}");
            2
        }
    }
}

fn parse_args(args: &[String]) -> Result<Option<Options>, String> {
    let Some(command) = args.first() else {
        return Err("the following arguments are required: command".to_owned());
    };
    match command.as_str() {
        "route-golden" => {}
        "-h" | "--help" => return Ok(None),
        value => {
            return Err(format!(
                "invalid choice: '{value}' (choose from 'route-golden')"
            ))
        }
    }
    let mut root = None;
    let mut manifest = None;
    let mut output = None;
    let mut runtime_root = None;
    let mut index = 1;
    while index < args.len() {
        let argument = args[index].as_str();
        if argument == "-h" {
            return Ok(None);
        }
        let (option, inline_value) = argument
            .split_once('=')
            .map_or((argument, None), |(option, value)| (option, Some(value)));
        let selected = if let Some((_, selected)) = EVAL_OPTIONS
            .iter()
            .find(|(candidate, _)| *candidate == option)
        {
            *selected
        } else {
            resolve_long_option_prefix(option, EVAL_OPTIONS).map_err(|error| match error {
                LongOptionError::Unrecognized => format!("unrecognized arguments: {argument}"),
                LongOptionError::Ambiguous(matches) => format!(
                    "ambiguous option: {option} could match {}",
                    matches.join(", ")
                ),
            })?
        };
        if selected == EvalOption::Help {
            return Ok(None);
        }
        let value = if let Some(value) = inline_value {
            value
        } else {
            index += 1;
            args.get(index)
                .ok_or_else(|| format!("argument {option}: expected one argument"))?
                .as_str()
        };
        match selected {
            EvalOption::Help => return Ok(None),
            EvalOption::Root => root = Some(PathBuf::from(value)),
            EvalOption::Manifest => manifest = Some(PathBuf::from(value)),
            EvalOption::Output => output = Some(PathBuf::from(value)),
            EvalOption::RuntimeRoot => runtime_root = Some(PathBuf::from(value)),
        }
        index += 1;
    }
    let root = match root {
        Some(root) => root,
        None => std::env::current_dir()
            .map_err(|error| format!("resolve current directory: {error}"))?,
    };
    let root = crate::path_resolution::resolve_non_strict(&root)?;
    let resolve_arg = |path: Option<PathBuf>| {
        path.map(|path| crate::path_resolution::resolve_non_strict(&path))
            .transpose()
    };
    let manifest = resolve_arg(manifest)?;
    let output = resolve_arg(output)?;
    let (Some(manifest), Some(output)) = (manifest, output) else {
        return Err("the following arguments are required: --manifest, --output".to_owned());
    };
    Ok(Some(Options {
        root,
        manifest,
        output,
        runtime_root,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_error_normalization_preserves_argparse_failure_class_and_digest() {
        let stderr = b"usage: route.py [-h]\nroute.py: error: argument --mode: invalid choice\n";
        let (status, route, failure) =
            normalize_route_result(2, b"", stderr, "repo-changing").expect("error maps");
        assert_eq!(status, "fail");
        assert_eq!(route["schema"], ROUTE_SCHEMA);
        assert_eq!(failure.code, "ARGUMENT_ERROR");
        assert_eq!(failure.class, "argument");
        assert_eq!(failure.exit_code, 2);
        assert_eq!(
            failure.stderr_sha256,
            "8b45c9c12c52a327356b3fe26ee46f954b791b14bfd2fc3ba1883bba1a39a80f"
        );
    }
}
