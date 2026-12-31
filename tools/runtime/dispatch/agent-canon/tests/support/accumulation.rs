// @dependency-start
// contract test
// responsibility Checks archived report collection and event evidence through the native CLI.
// upstream implementation ../../src/eval_accumulation_check.rs validates reports and hook records
// @dependency-end

use super::{fs, Command, Output, PathBuf, NATIVE};
use serde_json::{json, Value};

struct Archive {
    root: tempfile::TempDir,
    logs: PathBuf,
    registry: PathBuf,
}

fn event(id: &str) -> Value {
    json!({
        "hook_run_id": id, "timestamp": "2026-05-17T00:00:00Z", "status": "pass",
        "payload_fingerprint": "abcdef123456", "hook_log_namespace": "test",
    })
}

impl Archive {
    fn new() -> Self {
        let root = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
        fs::create_dir(root.path().join("source")).unwrap();
        let logs = root.path().join("runtime/archive/agent-canon-log");
        let registry = root.path().join("families.toml");
        fs::write(
            &registry,
            include_str!("../../../../../../eval/definitions/eval_result_families.toml"),
        )
        .unwrap();
        let archive = Self { root, logs, registry };
        archive.write("hook-runs/repo/test/hook.jsonl", &event("hook-1").to_string());
        archive.report("codex-agent-role");
        archive
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.logs.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("{text}\n")).unwrap();
    }

    fn report(&self, family: &str) {
        let id = format!("{family}-eval-20260517T010203040506Z-1234567890");
        let label = family.replace('-', "_").to_uppercase();
        self.write(
            &format!("eval-results/{family}/{id}-pass.md"),
            &format!("{label}_EVAL_RUN_ID={id}"),
        );
    }

    fn command(&self) -> Command {
        let mut command = Command::new(NATIVE);
        command
            .arg("eval-accumulation-check")
            .arg("--root")
            .arg(self.root.path().join("source"))
            .arg("--family-registry")
            .arg(&self.registry)
            .env_remove("AGENT_CANON_RUNTIME_ROOT")
            .env_remove("AGENT_CANON_HOOK_ARCHIVE_DIR")
            .env_remove("AGENT_CANON_LOG_ROOT")
            .env_remove("AGENT_CANON_SOURCE_REPOSITORY_ID")
            .env("AGENT_CANON_SOURCE_REPOSITORY_REMOTE", "https://github.com/example/eval.git");
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command()
            .arg("--runtime-root")
            .arg(self.root.path().join("runtime"))
            .args(args)
            .output()
            .unwrap()
    }

    fn counts(&self) -> Value {
        let result = self.run(&["--format", "json"]);
        assert!(result.status.success(), "{result:?}");
        serde_json::from_slice(&result.stdout).unwrap()
    }
}

#[test]
fn current_reports_exclude_historical_imports_and_transport_metadata() {
    let a = Archive::new();
    a.report("workflow-selection");
    a.write("hook-runs/repo/.spool-index.jsonl", r#"{"schema":"agent_canon.hook_spool_index.v1"}"#);
    a.write("hook-runs/legacy-import/old.jsonl", "{malformed}");
    a.write("hook-runs/old.jsonl", "{malformed}");
    let data = a.counts();
    for key in
        ["hook_files", "hook_entries", "workflow_selection_reports", "codex_agent_role_reports"]
    {
        assert_eq!(data[key], 1, "{key}");
    }
    assert_eq!(data["warning_count"], 0);
    let unmounted = a.command().output().unwrap();
    assert_eq!(unmounted.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unmounted.stdout).contains("log_archive_required"));

    let path = a.logs.join("eval-results");
    fs::create_dir(path.join("legacy-import")).unwrap();
    fs::rename(path.join("codex-agent-role"), path.join("legacy-import/codex-agent-role")).unwrap();
    let missing = a.run(&[]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stdout).contains("no-codex-agent-role-eval-reports"));
}

#[test]
fn duplicate_ids_block_collection_and_compact_output_stays_in_runtime() {
    let a = Archive::new();
    let second = "hook-runs/other/test/hook.jsonl";
    a.write(second, &event("hook-1").to_string());
    let compact = a.root.path().join("runtime/compact.json");
    let result = a.run(&["--compact-out", compact.to_str().unwrap()]);
    assert_eq!(result.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&result.stdout).contains("EVAL_ACCUMULATION_FINDING="));
    let summary: Value = serde_json::from_slice(&fs::read(compact).unwrap()).unwrap();
    assert_eq!(summary["status"], "fail");
    assert_eq!(summary["finding_counts"]["hook_run_id"], 1);
    let escaped = a.root.path().join("outside.json");
    let result = a.run(&["--compact-out", escaped.to_str().unwrap()]);
    assert!(!result.status.success() && result.stdout.is_empty() && !escaped.exists());
    a.write(second, &event("hook-2").to_string());
    assert_eq!(a.counts()["hook_entries"], 2);
}

#[test]
fn archived_warnings_and_blocking_events_are_distinct() {
    let a = Archive::new();
    let mut legacy = event("historical");
    legacy.as_object_mut().unwrap().remove("hook_log_namespace");
    a.write("hook-runs/repo/test/hook.jsonl", &legacy.to_string());
    assert_eq!(a.counts()["hook_legacy_missing_namespace"], 1);
    let mut behavior = event("behavior");
    behavior["prompt_capture_status"] = json!("missing");
    let mut candidate = event("candidate");
    candidate["candidate_workflows"] = json!(["example"]);
    let path = "hook-runs/repo/test/.hidden.jsonl";
    a.write(path, &format!("{{malformed}}\n{behavior}\n{candidate}"));
    assert_eq!(a.counts()["warning_count"], 3);
    behavior["schema"] = json!("agent-canon.behavior-event.v1");
    behavior["event_kind"] = json!("invalid");
    a.write(path, &behavior.to_string());
    let result = a.run(&[]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stdout).contains(".hidden.jsonl"));
}

#[test]
fn workflow_evidence_must_agree_with_its_attribution() {
    let a = Archive::new();
    let path = "hook-runs/repo/test/hook.jsonl";
    let mut base = event("owner");
    let fields = json!({
        "schema": "agent-canon.behavior-event.v1", "record_kind": "behavior_event",
        "event_id": "a".repeat(64), "hook_invocation_id": "owner", "hook_event_name": "UserPromptSubmit",
        "event_kind": "behavior_snapshot", "source": "behavior_event_assembly",
        "workflow_attribution_kind": "owner", "selected_workflows": ["example"], "workflow_owner": "example",
        "workflow_owner_workflows": ["example"], "workflow_context_workflows": [],
        "workflow_context_kind": "", "workflow_context_source": "", "prompt_capture_status": "present",
        "prompt_excerpt_redacted": "bounded prompt", "prompt_fingerprint": "b".repeat(16),
        "prompt_char_count": 14, "prompt_excerpt_truncated": false,
    });
    base.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
    a.write(path, &base.to_string());
    assert_eq!(a.counts()["blocking_finding_count"], 0);
    for (kind, patch) in [
        ("owner", json!({"workflow_owner":"other"})),
        (
            "owner",
            json!({"workflow_owner":"","workflow_owner_workflows":[], "selected_workflows":[]}),
        ),
        (
            "owner",
            json!({"workflow_context_workflows":["other"], "workflow_context_kind":"context_workflow"}),
        ),
        (
            "context",
            json!({"workflow_context_workflows":["example"], "workflow_selection_kind":"context_workflow",
                "workflow_context_kind":"context_workflow", "workflow_context_source":"recent_log",
                "workflow_context_timestamp":"2026-05-17T00:00:00Z","workflow_context_source_event":"UserPromptSubmit"}),
        ),
        ("missing", json!({"selected_workflow":"example"})),
    ] {
        let mut entry = base.clone();
        entry["workflow_attribution_kind"] = json!(kind);
        entry.as_object_mut().unwrap().extend(patch.as_object().unwrap().clone());
        a.write(path, &entry.to_string());
        let result = a.run(&[]);
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stdout)
            .contains(&format!("workflow-{kind}-fields-incoherent")));
    }
}

#[test]
fn additional_family_uses_the_supplied_registry() {
    let a = Archive::new();
    let registry = fs::read_to_string(&a.registry).unwrap();
    let roles = registry
        .split("[[families]]")
        .find(|part| part.contains("id = \"codex-agent-role\""))
        .unwrap();
    let custom = roles
        .replace("codex-agent-role", "abstract-review")
        .replace("CODEX_AGENT_ROLE", "ABSTRACT_REVIEW")
        .replace("codex_agent_role", "abstract_review");
    fs::write(&a.registry, format!("{registry}\n[[families]]{custom}")).unwrap();
    a.report("abstract-review");
    let result = a.run(&[]);
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("abstract-review:1"));
}

#[test]
fn summary_export_deduplicates_threads_and_excludes_prompt_text() {
    let a = Archive::new();
    let root = a.root.path();
    let source = root.join("project-é");
    let canon = root.join("source");
    fs::create_dir(&source).unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(NATIVE)
            .current_dir(root)
            .env("CODEX_HOME", root)
            .env("AGENT_CANON_RUNTIME_ROOT", root.join("runtime"))
            .env_remove("AGENT_CANON_HOOK_ARCHIVE_DIR")
            .env_remove("AGENT_CANON_LOG_ROOT")
            .env_remove("AGENT_CANON_SOURCE_REPOSITORY_ID")
            .env("AGENT_CANON_SOURCE_REPOSITORY_REMOTE", "https://github.com/example/session.git")
            .arg("export-codex-runtime-summary")
            .arg("--source-root")
            .arg(&source)
            .arg("--canon-root")
            .arg(&canon)
            .args([
                "--history-jsonl",
                "history.jsonl",
                "--sqlite-log",
                "logs.sqlite",
                "--recent-days",
                "5",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    assert!(run(&["--thread-id", ""]).contains("CODEX_RUNTIME_SUMMARY=skip"));
    let first = "019e64a8-041d-7080-a5d6-09fa11cc0435";
    let second = "019e64a8-041d-7080-a5d6-09fa11cc0436";
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let history =
        |id: &str| json!({"session_id":id, "ts":now, "text":"fixture prompt"}).to_string();
    fs::write(root.join("history.jsonl"), history(first)).unwrap();
    let db = rusqlite::Connection::open(root.join("logs.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE logs (id INTEGER PRIMARY KEY, ts INTEGER, ts_nanos INTEGER, level TEXT, target TEXT, feedback_log_body TEXT, thread_id TEXT, estimated_bytes INTEGER)").unwrap();
    for (level, target, body, size) in [
        ("INFO", "codex_core::session::turn", "post sampling token usage turn_id=turn-a total_usage_tokens=123456 estimated_token_count=110000 token_limit_reached=false model=gpt-5.5 codex.turn.reasoning_effort=xhigh", 1200),
        ("INFO", "codex_core::stream_events_utils", "ToolCall: exec_command {} turn.id=turn-a model=gpt-5.5", 100),
        ("TRACE", "codex_api::endpoint::responses_websocket", "model=gpt-5.5 codex.turn.reasoning_effort=xhigh", 50),
    ] {
        db.execute("INSERT INTO logs VALUES (NULL, ?, 0, ?, ?, ?, ?, ?)", rusqlite::params![now,level,target,body,first,size]).unwrap();
    }
    drop(db);
    let args = ["--thread-id", first, "--print-json"];
    let reply = run(&args);
    let read = |prefix: &str| {
        let path = reply.lines().find_map(|line| line.strip_prefix(prefix)).unwrap();
        fs::read_to_string(path).unwrap()
    };
    let (printed, _) = reply.split_once("CODEX_RUNTIME_SUMMARY=pass\n").unwrap();
    assert!(printed.contains("\\u00e9") && !printed.contains("fixture prompt"));
    let repeat = run(&args);
    assert!(repeat.contains("CODEX_RUNTIME_SUMMARY_STATUS=already-present"));
    assert!(repeat.contains("CODEX_RUNTIME_SUMMARY_INDEX_STATUS=already-present"));
    let record: Value = serde_json::from_str(&read("CODEX_RUNTIME_SUMMARY_OUTPUT=")).unwrap();
    let index: Value = serde_json::from_str(&read("CODEX_RUNTIME_SUMMARY_INDEX=")).unwrap();
    assert!(!record.to_string().contains("fixture prompt"));
    for key in ["conversation_id", "session_id", "thread_id"] {
        assert_eq!(record[key], first);
        assert_eq!(index[key], first);
    }
    assert_eq!(record["history"]["entry_count"], 1);
    assert_eq!(record["sqlite"]["row_count"], 3);
    assert_eq!(record["tokens"]["live_turn_count"], 1);
    assert_eq!(record["tokens"]["live_total_usage_tokens"], 123456);
    assert_eq!(record["tokens"]["latest_estimated_token_count"], 110000);
    assert_eq!(record["runtime"]["tool_call_counts"]["exec_command"], 1);
    assert_eq!(index["summary_path"], format!("chats/{first}/summary-no-git-head.jsonl"));
    fs::write(root.join("history.jsonl"), history(second)).unwrap();
    assert!(run(&["--all-threads"]).contains("CODEX_RUNTIME_SUMMARY_THREADS=2"));
    let index = read("CODEX_RUNTIME_SUMMARY_INDEX=");
    assert!(index.contains(first) && index.contains(second));
}
