#![cfg(target_os = "linux")]

use agent_canon::authority::{
    AttestationRequest, AttestedParent, NonEmptyTrimmedString, Nonce128, ParentRootAttestor,
};
use agent_canon::hook_event_log::{
    HookAppendResult, HookLogContext, HOOK_EVENT_SPOOL_DIR_ENV, HOOK_RESULTS_DIR_ENV,
    HOOK_RUN_NAMESPACE_ENV, HOOK_SOURCE_ROOT_ENV,
};
use agent_canon::log_repository_identity::SOURCE_REMOTE_ENV;
use agent_canon::python_json::{parse_json, JsonString, JsonValue};
use agent_canon::runtime_boundary::RUNTIME_ROOT_ENV;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let suffix = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "agent-canon-hook-event-native-{}-{suffix}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create isolated hook fixture");
        Self(fs::canonicalize(path).expect("canonicalize hook fixture"))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_git(root: &Path, args: &[&str]) -> Output {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .expect("run test fixture Git command")
}

fn git_ok(root: &Path, args: &[&str]) {
    let output = run_git(root, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn git_repo(root: &Path, remote: &str) {
    fs::create_dir_all(root).expect("create Git fixture root");
    let output = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .arg(root)
        .output()
        .expect("initialize Git fixture");
    assert!(
        output.status.success(),
        "git init: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    git_ok(root, &["remote", "add", "origin", remote]);
    git_ok(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "fixture",
        ],
    );
}

fn nonempty(value: impl Into<String>) -> NonEmptyTrimmedString {
    NonEmptyTrimmedString::new(value).expect("fixture purpose is non-empty")
}

fn attested_parent(root: &Path) -> AttestedParent {
    let request = AttestationRequest {
        cwd: root.to_path_buf(),
        explicit_root: Some(root.to_path_buf()),
        source_root: None,
        clone_root: None,
        topic_marker: None,
        gitmodules: None,
        owner_evidence: None,
        expected_remote: None,
        expected_module_digest: None,
        child_handoff_token: None,
        purpose: nonempty("hook-event-spool"),
        nonce: Nonce128::generate().expect("OS CSPRNG supplies a request nonce"),
    };
    ParentRootAttestor::new()
        .attest(&request)
        .expect("fixture parent root attests")
}

fn hook_entry_with_thread(run_id: &str, status: &str) -> JsonValue {
    let mut entry = hook_entry(run_id, status);
    let JsonValue::Object(object) = &mut entry else {
        unreachable!()
    };
    object.0.push((
        JsonString::from_text("codex_thread_id"),
        JsonValue::String(JsonString::from_text("caller-thread")),
    ));
    entry
}

fn hook_entry(run_id: &str, status: &str) -> JsonValue {
    parse_json(&format!(
        r#"{{"hook_run_id":"{run_id}","timestamp":"2026-07-18T00:00:00Z","payload_fingerprint":"fingerprint-{run_id}","status":"{status}"}}"#
    ))
    .expect("construct hook event input")
}

fn environment(values: &[(&str, &str)]) -> BTreeMap<String, String> {
    values
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn event_result(
    context: &HookLogContext,
    parent: &AttestedParent,
    run_id: &str,
) -> HookAppendResult {
    context.append(hook_entry(run_id, "pass"), Some(parent))
}

#[test]
fn test_hook_context_paths_preserve_override_and_runtime_namespace_precedence() {
    let source = TempDir::new();
    git_repo(source.path(), "https://github.com/Owner/Repo.git");
    let runtime = TempDir::new();
    let runtime_environment = environment(&[
        (RUNTIME_ROOT_ENV, runtime.path().to_str().unwrap()),
        (SOURCE_REMOTE_ENV, "https://github.com/Owner/Repo.git"),
        (HOOK_RUN_NAMESPACE_ENV, "  A B_C.D-E  "),
        ("DEVCONTAINER_PROJECT_NAME", "ignored-project"),
        ("COMPOSE_PROJECT_NAME", "ignored-compose"),
    ]);
    let default_context = HookLogContext {
        active_root: source.path().to_path_buf(),
        hook_name: "PostToolUse".to_owned(),
        override_path: String::new(),
        environment: runtime_environment.clone(),
    };
    let repository_key = "github.com-owner-repo-620c3a937ce854b7477cb210";
    let expected_root = runtime
        .path()
        .join("spool/hook-events")
        .join(repository_key);
    assert_eq!(default_context.spool_root().unwrap(), expected_root);
    assert_eq!(default_context.runtime_namespace(), "a-b_c.d-e");
    assert_eq!(
        default_context.event_path("event-a").unwrap(),
        expected_root.join("a-b_c.d-e/posttooluse/event-a.json")
    );

    let source_override = TempDir::new();
    git_repo(
        source_override.path(),
        "https://example.invalid/override.git",
    );
    let source_context = HookLogContext {
        environment: environment(&[(
            HOOK_SOURCE_ROOT_ENV,
            source_override.path().to_str().unwrap(),
        )]),
        ..default_context.clone()
    };
    assert_eq!(
        source_context.source_root().unwrap(),
        source_override.path()
    );

    let devcontainer_context = HookLogContext {
        environment: environment(&[
            ("DEVCONTAINER_PROJECT_NAME", "devcontainer-name"),
            ("COMPOSE_PROJECT_NAME", "compose-name"),
        ]),
        ..default_context.clone()
    };
    assert_eq!(
        devcontainer_context.runtime_namespace(),
        "devcontainer-name"
    );
    let compose_context = HookLogContext {
        environment: environment(&[("COMPOSE_PROJECT_NAME", "compose-name")]),
        ..default_context.clone()
    };
    assert_eq!(compose_context.runtime_namespace(), "compose-name");
    assert_eq!(
        HookLogContext {
            environment: BTreeMap::new(),
            ..default_context.clone()
        }
        .runtime_namespace(),
        "unknown-runtime"
    );

    let spool_override = runtime.path().join("spool/selected-events");
    let mut override_environment = runtime_environment.clone();
    override_environment.insert(
        HOOK_EVENT_SPOOL_DIR_ENV.to_owned(),
        spool_override.display().to_string(),
    );
    let override_context = HookLogContext {
        environment: override_environment,
        ..default_context.clone()
    };
    assert_eq!(
        override_context.spool_root().unwrap(),
        spool_override.join(repository_key)
    );

    let results_dir = source.path().join("legacy-results");
    let legacy_context = HookLogContext {
        active_root: source.path().to_path_buf(),
        hook_name: "PostToolUse".to_owned(),
        override_path: String::new(),
        environment: environment(&[(HOOK_RESULTS_DIR_ENV, results_dir.to_str().unwrap())]),
    };
    assert!(legacy_context.explicit_log_sink());
    assert_eq!(
        legacy_context.spool_root().unwrap(),
        results_dir.join(".event-spool")
    );

    let explicit_path = source.path().join("legacy-hook.jsonl");
    let direct_context = HookLogContext {
        active_root: source.path().to_path_buf(),
        hook_name: "PostToolUse".to_owned(),
        override_path: explicit_path.display().to_string(),
        environment: BTreeMap::new(),
    };
    assert!(direct_context.explicit_log_sink());
    assert_eq!(
        direct_context.spool_root().unwrap(),
        PathBuf::from(format!("{}.events", explicit_path.display()))
    );
    assert_eq!(direct_context.runtime_namespace(), "direct-log-override");
    assert_eq!(
        direct_context.event_path("run-a").unwrap(),
        PathBuf::from(format!(
            "{}.events/direct-log-override/posttooluse/run-a.json",
            explicit_path.display()
        ))
    );
}

#[test]
fn test_hook_append_writes_independent_ascii_bytes_and_classifies_no_replace_results() {
    let root = TempDir::new();
    git_repo(root.path(), "https://example.invalid/hook-parent.git");
    let parent = Arc::new(attested_parent(root.path()));
    let override_path = root.path().join("legacy-hook.jsonl");
    let context = Arc::new(HookLogContext {
        active_root: root.path().to_path_buf(),
        hook_name: "Post Tool Use".to_owned(),
        override_path: override_path.display().to_string(),
        environment: environment(&[
            (SOURCE_REMOTE_ENV, "https://github.com/Owner/Repo.git"),
            (HOOK_RUN_NAMESPACE_ENV, "Test Runtime"),
            ("CODEX_THREAD_ID", "trace-from-thread"),
            ("CODEX_SESSION_ID", "trace-from-session"),
        ]),
    });

    let event = hook_entry_with_thread("event-a", "pass");
    let expected = b"{\"codex_thread_id\":\"caller-thread\",\"codex_trace_key\":\"trace-from-thread\",\"hook_log_namespace\":\"test-runtime\",\"hook_run_id\":\"event-a\",\"payload_fingerprint\":\"fingerprint-event-a\",\"source_repo_key\":\"github.com-owner-repo-620c3a937ce854b7477cb210\",\"status\":\"pass\",\"timestamp\":\"2026-07-18T00:00:00Z\"}\n";
    let first = context.append(event, Some(&parent));
    assert_eq!(
        (first.status.as_str(), first.error_code.as_str()),
        ("spooled", "")
    );
    assert_eq!(
        first.spool_path,
        root.path()
            .join("legacy-hook.jsonl.events/test-runtime/post-tool-use/event-a.json")
    );
    assert_eq!(fs::read(&first.spool_path).unwrap(), expected);
    assert_eq!(first.event_sha256, sha256_hex(expected));

    let duplicate = context.append(hook_entry_with_thread("event-a", "pass"), Some(&parent));
    assert_eq!(
        (duplicate.status.as_str(), duplicate.error_code.as_str()),
        ("duplicate", "")
    );
    let conflict = context.append(hook_entry_with_thread("event-a", "warn"), Some(&parent));
    assert_eq!(
        (conflict.status.as_str(), conflict.error_code.as_str()),
        ("failed", "spool_conflict")
    );
    assert_eq!(fs::read(&first.spool_path).unwrap(), expected);

    let unattested = context.append(hook_entry("event-unattested", "pass"), None);
    assert_eq!(
        (unattested.status.as_str(), unattested.error_code.as_str()),
        ("failed", "parent_unattested")
    );
    assert!(!unattested.spool_path.exists());

    let barrier = Arc::new(Barrier::new(3));
    let handles = ["event-b", "event-c"]
        .into_iter()
        .map(|run_id| {
            let context = Arc::clone(&context);
            let parent = Arc::clone(&parent);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                event_result(&context, &parent, run_id)
            })
        })
        .collect::<Vec<_>>();
    barrier.wait();
    let distinct = handles
        .into_iter()
        .map(|handle| handle.join().expect("join distinct hook event"))
        .collect::<Vec<_>>();
    assert!(distinct.iter().all(|result| result.status == "spooled"));
    assert_ne!(distinct[0].spool_path, distinct[1].spool_path);
    for result in distinct {
        let bytes = fs::read(&result.spool_path).unwrap();
        assert!(bytes.ends_with(b"\n"));
        assert_eq!(result.event_sha256, sha256_hex(&bytes));
    }

    let barrier = Arc::new(Barrier::new(3));
    let handles = (0..2)
        .map(|_| {
            let context = Arc::clone(&context);
            let parent = Arc::clone(&parent);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                event_result(&context, &parent, "event-contended")
            })
        })
        .collect::<Vec<_>>();
    barrier.wait();
    let contended = handles
        .into_iter()
        .map(|handle| handle.join().expect("join contended hook event"))
        .collect::<Vec<_>>();
    let mut statuses = contended
        .iter()
        .map(|result| result.status.as_str())
        .collect::<Vec<_>>();
    statuses.sort_unstable();
    assert_eq!(statuses, ["duplicate", "spooled"]);
    assert_eq!(contended[0].spool_path, contended[1].spool_path);
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
