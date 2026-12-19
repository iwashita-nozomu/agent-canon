// @dependency-start
// contract implementation
// responsibility Projects one selected run's completed subagent hook events into the single-agent-loop trace input.
// upstream design ../../../../../agents/skills/adaptive-improvement-loop.md owns when trace comparison is selected and its interpretation limits
// upstream implementation behavior_event_assembly.rs owns the behavior-event schema and subagent fields
// upstream implementation runtime_boundary.rs owns read-only external runtime path access
// downstream implementation main.rs exposes the native CLI command
// @dependency-end

use crate::runtime_boundary::RuntimeArtifactBoundary;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

pub const SELECTOR: &str = "export-agent-loop-traces";
const EVENT_SCHEMA: &str = "agent-canon.behavior-event.v1";
const EVENT_KIND: &str = "behavior_event";
const HELP: &str = "usage: agent-canon export-agent-loop-traces --events-dir PATH --trace-id ID --codex-trace-key KEY [--root PATH] [--runtime-root PATH]\n\nProject completed PostToolUse subagent events from one selected run into the single-agent-loop traces.jsonl input. JSONL is written to stdout.\n\noptions:\n  -h, --help              show this help message and exit\n  --events-dir PATH       flat hook-event directory relative to the runtime root\n  --trace-id ID           task/repetition ID used by the evaluation\n  --codex-trace-key KEY   exact Codex trace key for the selected run\n  --root PATH             AgentCanon source root (default: current directory)\n  --runtime-root PATH     external runtime root; defaults to AGENT_CANON_RUNTIME_ROOT\n";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Options {
    events_dir: PathBuf,
    trace_id: String,
    codex_trace_key: String,
    source_root: PathBuf,
    runtime_root: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct TraceRow {
    trace_id: String,
    agent: String,
    ts: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TimedRow {
    timestamp: OffsetDateTime,
    event_id: String,
    row: TraceRow,
}

fn parse_arguments(args: &[String]) -> Result<Option<Options>, String> {
    let mut events_dir = None;
    let mut trace_id = None;
    let mut codex_trace_key = None;
    let mut source_root = None;
    let mut runtime_root = None;
    let mut index = 0;

    while index < args.len() {
        let option = args[index].as_str();
        if matches!(option, "-h" | "--help") {
            return Ok(None);
        }
        let value = args
            .get(index + 1)
            .filter(|value| !value.starts_with('-'))
            .ok_or_else(|| format!("{option} requires a value"))?;
        match option {
            "--events-dir" if events_dir.is_none() => events_dir = Some(PathBuf::from(value)),
            "--trace-id" if trace_id.is_none() => trace_id = Some(value.clone()),
            "--codex-trace-key" if codex_trace_key.is_none() => {
                codex_trace_key = Some(value.clone())
            }
            "--root" if source_root.is_none() => source_root = Some(PathBuf::from(value)),
            "--runtime-root" if runtime_root.is_none() => runtime_root = Some(PathBuf::from(value)),
            "--events-dir" | "--trace-id" | "--codex-trace-key" | "--root" | "--runtime-root" => {
                return Err(format!("{option} may be supplied only once"))
            }
            _ => return Err(format!("unknown option: {option}")),
        }
        index += 2;
    }

    let events_dir = events_dir.ok_or_else(|| "--events-dir is required".to_owned())?;
    if !is_safe_relative_path(&events_dir) {
        return Err("--events-dir must be a relative path inside the external runtime root".into());
    }
    let trace_id = trace_id.ok_or_else(|| "--trace-id is required".to_owned())?;
    let codex_trace_key =
        codex_trace_key.ok_or_else(|| "--codex-trace-key is required".to_owned())?;
    if trace_id.trim().is_empty() || trace_id.chars().any(char::is_control) {
        return Err("--trace-id must be non-empty and contain no control characters".into());
    }
    if codex_trace_key.trim().is_empty() || codex_trace_key.chars().any(char::is_control) {
        return Err("--codex-trace-key must be non-empty and contain no control characters".into());
    }

    Ok(Some(Options {
        events_dir,
        trace_id,
        codex_trace_key,
        source_root: source_root.unwrap_or(env::current_dir().map_err(|error| error.to_string())?),
        runtime_root,
    }))
}

fn is_safe_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && !path.is_absolute()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn object_field<'a>(value: &'a Value, field: &str) -> Option<&'a Value> {
    value.as_object()?.get(field)
}

fn required_string(value: &Value, field: &str) -> Result<String, String> {
    let text = object_field(value, field)
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| format!("event is missing a non-empty {field}"))?;
    Ok(text.to_owned())
}

fn event_targets(value: &Value) -> Result<Vec<String>, String> {
    if let Some(targets) = object_field(value, "subagent_targets").and_then(Value::as_array) {
        if !targets.is_empty() {
            let mut unique = BTreeSet::new();
            let mut result = Vec::with_capacity(targets.len());
            for target in targets {
                let target = target
                    .as_str()
                    .filter(|target| !target.trim().is_empty())
                    .ok_or_else(|| "event contains an invalid subagent target".to_owned())?;
                if target.chars().any(char::is_control) {
                    return Err("event contains a subagent target with control characters".into());
                }
                if unique.insert(target.to_owned()) {
                    result.push(target.to_owned());
                }
            }
            return Ok(result);
        }
    }

    let identity = object_field(value, "subagent_target")
        .and_then(Value::as_str)
        .filter(|identity| !identity.trim().is_empty())
        .or_else(|| {
            object_field(value, "subagent_agent_type")
                .and_then(Value::as_str)
                .filter(|identity| !identity.trim().is_empty())
        })
        .ok_or_else(|| "event is missing a subagent target or agent type".to_owned())?;
    if identity.chars().any(char::is_control) {
        return Err("event contains a subagent identity with control characters".into());
    }
    Ok(vec![identity.to_owned()])
}

fn project_events(
    events: &[Value],
    trace_id: &str,
    selected_codex_trace_key: &str,
) -> Result<Vec<TraceRow>, String> {
    let mut by_event_id: BTreeMap<String, Vec<TimedRow>> = BTreeMap::new();

    for (index, event) in events.iter().enumerate() {
        let schema = required_string(event, "schema")?;
        let record_kind = required_string(event, "record_kind")?;
        if schema != EVENT_SCHEMA || record_kind != EVENT_KIND {
            return Err(format!(
                "event {index} has an unsupported schema or record kind"
            ));
        }

        let hook_event_name = required_string(event, "hook_event_name")?;
        if hook_event_name != "PostToolUse" {
            continue;
        }
        let subagent_invoked = object_field(event, "subagent_invoked")
            .and_then(Value::as_bool)
            .ok_or_else(|| format!("PostToolUse event {index} has no boolean subagent_invoked"))?;
        if !subagent_invoked {
            continue;
        }

        let trace_key = required_string(event, "codex_trace_key")?;
        if trace_key != selected_codex_trace_key {
            continue;
        }
        let event_id = required_string(event, "event_id")?;
        let timestamp = required_string(event, "timestamp")?;
        let parsed_timestamp = OffsetDateTime::parse(&timestamp, &Rfc3339)
            .map_err(|_| format!("PostToolUse event {index} has an invalid RFC 3339 timestamp"))?;
        let targets = event_targets(event)?;
        let rows = targets
            .into_iter()
            .map(|agent| TimedRow {
                timestamp: parsed_timestamp,
                event_id: event_id.clone(),
                row: TraceRow {
                    trace_id: trace_id.to_owned(),
                    agent,
                    ts: timestamp.clone(),
                },
            })
            .collect::<Vec<_>>();

        match by_event_id.get(&event_id) {
            Some(previous) if previous != &rows => {
                return Err(format!("event identity conflicts for {event_id}"));
            }
            Some(_) => {}
            None => {
                by_event_id.insert(event_id, rows);
            }
        }
    }

    let mut rows = by_event_id.into_values().flatten().collect::<Vec<_>>();
    if rows.is_empty() {
        return Err("no completed subagent invocation matched the selected Codex trace key".into());
    }
    rows.sort_by(|left, right| {
        left.timestamp
            .cmp(&right.timestamp)
            .then_with(|| left.event_id.cmp(&right.event_id))
            .then_with(|| left.row.agent.cmp(&right.row.agent))
    });
    Ok(rows.into_iter().map(|entry| entry.row).collect())
}

fn read_events(
    boundary: &RuntimeArtifactBoundary,
    relative_dir: &Path,
) -> Result<Vec<Value>, String> {
    let resolved_dir = boundary
        .resolve(relative_dir)
        .map_err(|error| error.to_string())?;
    let metadata = fs::symlink_metadata(&resolved_dir)
        .map_err(|error| format!("cannot inspect event directory: {error}"))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("event path is not a real directory".into());
    }

    let mut file_names = Vec::new();
    for entry in fs::read_dir(&resolved_dir)
        .map_err(|error| format!("cannot list event directory: {error}"))?
    {
        let entry = entry.map_err(|error| format!("cannot list event directory: {error}"))?;
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot inspect event entry: {error}"))?;
        if !file_type.is_file() || file_type.is_symlink() {
            return Err("event directory must contain only regular event files".into());
        }
        if entry
            .path()
            .extension()
            .and_then(|extension| extension.to_str())
            != Some("json")
        {
            return Err("event directory must contain only .json event files".into());
        }
        file_names.push(entry.file_name());
    }
    file_names.sort();
    if file_names.is_empty() {
        return Err("event directory contains no hook events".into());
    }

    file_names
        .into_iter()
        .map(|name| {
            let relative_file = relative_dir.join(name);
            let bytes = boundary
                .read_bytes(&relative_file)
                .map_err(|error| error.to_string())?
                .ok_or_else(|| format!("event file disappeared: {}", relative_file.display()))?;
            serde_json::from_slice(&bytes).map_err(|error| {
                format!(
                    "event file is not valid JSON: {}: {error}",
                    relative_file.display()
                )
            })
        })
        .collect()
}

fn run_export(options: &Options, output: &mut impl Write) -> Result<usize, String> {
    let boundary = RuntimeArtifactBoundary::for_source(
        &options.source_root,
        options.runtime_root.as_deref(),
        false,
    )
    .map_err(|error| error.to_string())?;
    let events = read_events(&boundary, &options.events_dir)?;
    let rows = project_events(&events, &options.trace_id, &options.codex_trace_key)?;
    for row in &rows {
        serde_json::to_writer(&mut *output, row).map_err(|error| error.to_string())?;
        output.write_all(b"\n").map_err(|error| error.to_string())?;
    }
    Ok(rows.len())
}

pub fn run(args: &[String]) -> i32 {
    let options = match parse_arguments(args) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{HELP}");
            return 0;
        }
        Err(error) => {
            eprintln!("{HELP}{SELECTOR}: error: {error}");
            return 2;
        }
    };

    let stdout = io::stdout();
    let mut output = stdout.lock();
    match run_export(&options, &mut output) {
        Ok(_) => 0,
        Err(error) => {
            eprintln!("{SELECTOR}: {error}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_arguments, project_events, read_events, run_export, Options, TraceRow};
    use crate::runtime_boundary::RuntimeArtifactBoundary;
    use serde_json::{json, Value};
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn event(
        hook_event_name: &str,
        trace_key: Option<&str>,
        event_id: &str,
        timestamp: &str,
        invoked: bool,
        target: Option<&str>,
        targets: &[&str],
    ) -> Value {
        let mut value = json!({
            "schema": "agent-canon.behavior-event.v1",
            "record_kind": "behavior_event",
            "hook_event_name": hook_event_name,
            "event_id": event_id,
            "timestamp": timestamp,
            "subagent_invoked": invoked,
            "subagent_targets": targets,
        });
        if let Some(trace_key) = trace_key {
            value["codex_trace_key"] = json!(trace_key);
        }
        if let Some(target) = target {
            value["subagent_target"] = json!(target);
        }
        value
    }

    #[test]
    fn projects_only_completed_subagent_events_for_the_selected_trace() {
        let events = vec![
            event(
                "PreToolUse",
                Some("session-a"),
                "pre-1",
                "2026-12-17T01:00:00Z",
                true,
                Some("worker"),
                &[],
            ),
            event(
                "PostToolUse",
                Some("session-b"),
                "other-session",
                "2026-12-17T01:00:01Z",
                true,
                Some("worker"),
                &[],
            ),
            event(
                "PostToolUse",
                Some("session-a"),
                "plain-tool",
                "2026-12-17T01:00:02Z",
                false,
                None,
                &[],
            ),
            event(
                "PostToolUse",
                Some("session-a"),
                "call-1",
                "2026-12-17T01:00:03Z",
                true,
                None,
                &["reviewer", "worker"],
            ),
        ];

        let rows = project_events(&events, "case-7-rep-0", "session-a")
            .expect("selected completed call projects");

        assert_eq!(
            rows,
            vec![
                TraceRow {
                    trace_id: "case-7-rep-0".to_owned(),
                    agent: "reviewer".to_owned(),
                    ts: "2026-12-17T01:00:03Z".to_owned(),
                },
                TraceRow {
                    trace_id: "case-7-rep-0".to_owned(),
                    agent: "worker".to_owned(),
                    ts: "2026-12-17T01:00:03Z".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn missing_trace_identity_or_agent_target_fails_closed() {
        let missing_trace = event(
            "PostToolUse",
            None,
            "call-no-trace",
            "2026-12-17T01:00:03Z",
            true,
            Some("worker"),
            &[],
        );
        assert!(
            project_events(&[missing_trace], "case-1-rep-0", "session-a")
                .expect_err("trace identity is required")
                .contains("codex_trace_key")
        );

        let missing_target = event(
            "PostToolUse",
            Some("session-a"),
            "call-no-target",
            "2026-12-17T01:00:03Z",
            true,
            None,
            &[],
        );
        assert!(
            project_events(&[missing_target], "case-1-rep-0", "session-a")
                .expect_err("agent target is required")
                .contains("subagent target or agent type")
        );
    }

    #[test]
    fn uses_agent_type_when_target_is_not_recorded() {
        let mut invocation = event(
            "PostToolUse",
            Some("session-a"),
            "call-with-agent-type",
            "2026-12-17T01:00:03Z",
            true,
            None,
            &[],
        );
        invocation["subagent_agent_type"] = json!("reviewer");

        let rows = project_events(&[invocation], "case-1-rep-0", "session-a")
            .expect("agent type identifies the invocation");
        assert_eq!(rows[0].agent, "reviewer");
    }

    #[test]
    fn malformed_timestamp_and_empty_match_are_not_reported_as_a_trace() {
        let bad_timestamp = event(
            "PostToolUse",
            Some("session-a"),
            "bad-time",
            "not-a-time",
            true,
            Some("worker"),
            &[],
        );
        assert!(
            project_events(&[bad_timestamp], "case-1-rep-0", "session-a")
                .expect_err("timestamp must parse")
                .contains("RFC 3339")
        );

        let no_agent_calls = event(
            "PostToolUse",
            Some("session-a"),
            "no-agent",
            "2026-12-17T01:00:03Z",
            false,
            None,
            &[],
        );
        assert!(
            project_events(&[no_agent_calls], "case-1-rep-0", "session-a")
                .expect_err("an empty trace is not a covered chain")
                .contains("no completed subagent invocation")
        );
    }

    #[test]
    fn reads_only_the_selected_external_runtime_directory_and_emits_jsonl() {
        let temporary = tempdir().expect("temporary root");
        let root = temporary.path().canonicalize().unwrap();
        let source = root.join("source");
        let runtime = root.join("runtime");
        let events_dir = runtime.join("spool/hook-events/repo/run-7/posttooluse");
        fs::create_dir_all(&source).expect("source directory");
        fs::create_dir_all(&events_dir).expect("selected event directory");
        let event_path = events_dir.join("hook-1.json");
        fs::write(
            &event_path,
            serde_json::to_vec(&event(
                "PostToolUse",
                Some("session-a"),
                "call-1",
                "2026-12-17T01:00:03Z",
                true,
                Some("worker"),
                &[],
            ))
            .expect("event JSON"),
        )
        .expect("write event");

        let boundary = RuntimeArtifactBoundary::for_source(&source, Some(&runtime), false)
            .expect("external read-only runtime boundary");
        let relative_dir = PathBuf::from("spool/hook-events/repo/run-7/posttooluse");
        let events = read_events(&boundary, &relative_dir).expect("read selected event files");
        let options = Options {
            events_dir: relative_dir,
            trace_id: "case-7-rep-0".to_owned(),
            codex_trace_key: "session-a".to_owned(),
            source_root: source,
            runtime_root: Some(runtime),
        };
        let mut output = Vec::new();
        let count = run_export(&options, &mut output).expect("project selected trace");
        let rows = String::from_utf8(output).expect("JSONL is UTF-8");
        let parsed = rows
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("valid JSON line"))
            .collect::<Vec<_>>();

        assert_eq!(events.len(), 1);
        assert_eq!(count, 1);
        assert_eq!(
            parsed,
            vec![json!({
                "trace_id": "case-7-rep-0",
                "agent": "worker",
                "ts": "2026-12-17T01:00:03Z"
            })]
        );
        assert!(event_path.is_file());
    }

    #[test]
    fn arguments_require_a_selected_event_scope_and_trace_identity() {
        let parsed = parse_arguments(&[
            "--events-dir".into(),
            "spool/events".into(),
            "--trace-id".into(),
            "case-1-rep-0".into(),
            "--codex-trace-key".into(),
            "session-a".into(),
        ])
        .expect("valid arguments")
        .expect("not help");
        assert_eq!(parsed.events_dir, PathBuf::from("spool/events"));
        assert_eq!(parsed.trace_id, "case-1-rep-0");
        assert_eq!(parsed.codex_trace_key, "session-a");

        assert!(
            parse_arguments(&["--events-dir".into(), "../events".into()])
                .expect_err("path traversal is rejected")
                .contains("relative path")
        );
    }
}
