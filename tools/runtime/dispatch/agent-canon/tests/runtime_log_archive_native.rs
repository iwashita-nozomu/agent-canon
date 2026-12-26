use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NATIVE: &str = env!("CARGO_BIN_EXE_agent-canon");

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn init_repo(root: &Path) {
    fs::create_dir_all(root).unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Runtime Archive Test"]);
    git(
        root,
        &[
            "config",
            "user.email",
            "runtime-archive-test@example.invalid",
        ],
    );
    fs::write(root.join("README.md"), "runtime archive fixture\n").unwrap();
    git(root, &["add", "README.md"]);
    git(root, &["commit", "-m", "fixture source"]);
}

fn archive_command(
    source: &Path,
    canon: &Path,
    archive: &Path,
    runtime: &Path,
    remote: &str,
    args: &[&str],
) -> Output {
    let mut command = Command::new(NATIVE);
    command
        .arg("runtime-log-archive-git")
        .arg("--source-root")
        .arg(source)
        .arg("--canon-root")
        .arg(canon)
        .arg("--archive-root")
        .arg(archive)
        .arg("--runtime-root")
        .arg(runtime)
        .arg("--remote")
        .arg(remote)
        .args(args);
    command.output().unwrap()
}

fn bare_archive_remote(root: &Path) -> PathBuf {
    let remote = root.join("archive-remote.git");
    git(root, &["init", "-q", "--bare", remote.to_str().unwrap()]);
    let seed = root.join("archive-seed");
    init_repo(&seed);
    git(
        &seed,
        &["remote", "add", "origin", remote.to_str().unwrap()],
    );
    git(&seed, &["push", "-u", "origin", "main"]);
    remote
}

fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf, PathBuf) {
    let temp = std::env::temp_dir();
    #[cfg(unix)]
    let temp = temp.canonicalize().unwrap();
    let temporary = tempfile::tempdir_in(temp).unwrap();
    let root = temporary.path();
    let source = root.join("source");
    let canon = root.join("agent-canon");
    let archive = root.join("archive");
    let runtime = root.join("runtime");
    init_repo(&source);
    init_repo(&canon);
    fs::create_dir_all(&runtime).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&runtime, fs::Permissions::from_mode(0o700)).unwrap();
    }
    git(
        &source,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/example/source.git",
        ],
    );
    (temporary, source, canon, archive, runtime)
}

#[test]
fn native_cli_exposes_all_archive_subcommands() {
    let output = Command::new(NATIVE)
        .args(["runtime-log-archive-git", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for command in [
        "repo-key",
        "ensure",
        "status",
        "check-clean",
        "archive-eval",
        "archive-agent-report",
        "push",
        "sync",
    ] {
        assert!(help.contains(command), "missing {command} in {help}");
    }
}

#[test]
fn archive_retention_reports_and_eval_publication_preserve_contracts() {
    let (temporary, source, canon, archive, runtime) = fixture();
    let remote = bare_archive_remote(temporary.path());
    let run = |args: &[&str]| {
        archive_command(
            &source,
            &canon,
            &archive,
            &runtime,
            remote.to_str().unwrap(),
            args,
        )
    };
    let status = || {
        git(
            &source,
            &["status", "--porcelain=v1", "--untracked-files=all"],
        )
    };
    let key = run(&["repo-key"]);
    assert!(key.status.success());
    assert!(String::from_utf8_lossy(&key.stdout)
        .contains("RUNTIME_LOG_ARCHIVE_REPO_KEY=github.com-example-source-"));
    let before = status();
    let retained = run(&["sync", "--no-push"]);
    assert!(retained.status.success());
    assert!(String::from_utf8_lossy(&retained.stdout)
        .contains("RUNTIME_LOG_ARCHIVE_SYNC=partial_retained"));
    assert_eq!(status(), before);

    let reports = source.join("reports/agents");
    fs::create_dir_all(reports.join("run-1")).unwrap();
    fs::write(reports.join("run-1/review.md"), "durable report\n").unwrap();
    fs::create_dir_all(reports.join("unselected")).unwrap();
    let unselected = reports.join("unselected/review.md");
    fs::write(&unselected, b"unselected report").unwrap();
    assert!(run(&["sync", "--no-push"]).status.success());
    assert!(!archive.join("agent-reports").exists());
    let marker = |output: &Output, key: &str| {
        assert!(output.status.success(), "{output:?}");
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .unwrap()
            .to_owned()
    };
    let snapshot = run(&[
        "archive-agent-report",
        "--report-dir",
        reports.join("run-1").to_str().unwrap(),
    ]);
    marker(&snapshot, "RUNTIME_LOG_ARCHIVE_AGENT_REPORT=pass");
    let key = marker(&snapshot, "RUNTIME_LOG_ARCHIVE_REPO_KEY=");
    let snapshots = fs::read_dir(archive.join("agent-reports").join(key).join("run-1"))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(snapshots.len(), 1);
    assert_eq!(
        fs::read(snapshots[0].path().join("review.md")).unwrap(),
        b"durable report\n"
    );

    let spool = runtime.join("spool/eval-run-1");
    fs::create_dir_all(spool.join("eval-results")).unwrap();
    fs::create_dir_all(spool.join("producer-logs")).unwrap();
    fs::write(
        spool.join("collection.json"),
        r#"{"schema":"agent_canon.eval_collection.v1","run_id":"eval-run-1"}"#,
    )
    .unwrap();
    let file = spool.join("eval-results/result.json");
    let bytes = br#"{"schema":"fixture.result.v1","status":"pass"}"#;
    fs::write(&file, bytes).unwrap();
    let publish = || {
        run(&[
            "archive-eval",
            "--spool-root",
            spool.to_str().unwrap(),
            "--run-id",
            "eval-run-1",
        ])
    };
    let published = publish();
    assert_eq!(
        marker(&published, "RUNTIME_LOG_ARCHIVE_EVAL_STATUS="),
        "committed"
    );
    assert_eq!(
        fs::read(archive.join("eval-results/result.json")).unwrap(),
        bytes
    );
    let branch = marker(&published, "RUNTIME_LOG_ARCHIVE_BRANCH=");
    let head = || {
        git(
            &remote,
            &["rev-parse", "--verify", &format!("refs/heads/{branch}")],
        )
    };
    let committed = head();
    fs::write(
        &file,
        br#"{"schema":"fixture.result.v1","status":"different"}"#,
    )
    .unwrap();
    let conflict = publish();
    assert!(!conflict.status.success());
    assert!(format!(
        "{}{}",
        String::from_utf8_lossy(&conflict.stdout),
        String::from_utf8_lossy(&conflict.stderr)
    )
    .contains("eval_archive_conflict"));
    fs::write(&file, bytes).unwrap();
    let retry = publish();
    assert_eq!(
        marker(&retry, "RUNTIME_LOG_ARCHIVE_EVAL_STATUS="),
        "duplicate_noop"
    );
    assert_eq!(marker(&retry, "RUNTIME_LOG_ARCHIVE_EVAL_NEW_FILES="), "0");
    assert_eq!(head(), committed);
    assert_eq!(fs::read(&unselected).unwrap(), b"unselected report");
    assert!(!snapshots[0]
        .path()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("unselected")
        .exists());
}

#[test]
fn host_issue_receipts_use_the_existing_repository_archive_without_a_resident() {
    let (temporary, source, canon, archive, runtime) = fixture();
    let remote = bare_archive_remote(temporary.path());
    let stage = |repository: &str| {
        let url = format!("https://github.com/{repository}/issues/45");
        let output = Command::new(NATIVE)
            .args([
                "issue-sync",
                "--repo",
                repository,
                "--stage-publication-receipt",
                "--receipt-number",
                "45",
                "--receipt-url",
                &url,
                "--receipt-state",
                "open",
                "--receipt-action",
                "create",
            ])
            .arg("--runtime-root")
            .arg(&runtime)
            .current_dir(&source)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        PathBuf::from(
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["receipt"]
                .as_str()
                .unwrap(),
        )
    };
    let current = stage("example/source");
    let other = stage("example/other");
    let raw = runtime.join("spool/private-feedback/raw/preserved.txt");
    fs::create_dir_all(raw.parent().unwrap()).unwrap();
    fs::write(&raw, b"synthetic raw feedback, must stay local").unwrap();
    let bytes = fs::read(&current).unwrap();
    let run = || {
        archive_command(
            &source,
            &canon,
            &archive,
            &runtime,
            remote.to_str().unwrap(),
            &["sync"],
        )
    };
    let first = run();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let output = String::from_utf8_lossy(&first.stdout);
    let branch = output
        .lines()
        .find_map(|line| line.strip_prefix("RUNTIME_LOG_ARCHIVE_BRANCH="))
        .unwrap();
    let relative = "feedback/issue-packets/published/example/source/45.json";
    let published = git(
        &remote,
        &["show", &format!("refs/heads/{branch}:{relative}")],
    );
    assert_eq!(published.as_bytes(), &bytes);
    assert!(!archive
        .join("feedback/issue-packets/published/example/other/45.json")
        .exists());
    assert!(!archive.join("raw/preserved.txt").exists());
    assert_eq!(fs::read(&current).unwrap(), bytes);
    assert!(other.is_file() && raw.is_file());
    let head = git(&remote, &["rev-parse", &format!("refs/heads/{branch}")]);
    let retry = run();
    assert!(
        retry.status.success(),
        "{}",
        String::from_utf8_lossy(&retry.stderr)
    );
    assert_eq!(
        git(&remote, &["rev-parse", &format!("refs/heads/{branch}")]),
        head
    );
}

#[test]
fn sync_publishes_to_the_selected_local_archive_branch_and_reads_back_clean_state() {
    let (temporary, source, canon, archive, runtime) = fixture();
    let root = temporary.path();
    let remote = bare_archive_remote(root);

    let ensure = archive_command(
        &source,
        &canon,
        &archive,
        &runtime,
        remote.to_str().unwrap(),
        &["ensure"],
    );
    assert!(
        ensure.status.success(),
        "{}",
        String::from_utf8_lossy(&ensure.stdout)
    );
    assert!(String::from_utf8_lossy(&ensure.stdout).contains("RUNTIME_LOG_ARCHIVE_ENSURE=pass"));

    let sync = archive_command(
        &source,
        &canon,
        &archive,
        &runtime,
        remote.to_str().unwrap(),
        &["sync"],
    );
    assert!(
        sync.status.success(),
        "{}",
        String::from_utf8_lossy(&sync.stdout)
    );
    assert!(String::from_utf8_lossy(&sync.stdout).contains("RUNTIME_LOG_ARCHIVE_SYNC=pass"));
    assert!(
        String::from_utf8_lossy(&sync.stdout).contains("RUNTIME_LOG_ARCHIVE_PUSH_STATUS=committed")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let tools = root.join("tools");
        let calls = root.join("github-calls");
        fs::create_dir(&tools).unwrap();
        let gh = tools.join("gh");
        fs::write(
            &gh,
            r#"#!/bin/sh
set -eu
printf '%s\n' "$4" >> "$GH_CALLS"
case "$4" in
  repos/example/source)
    case "${GH_RESPONSE:-available}" in
      unauthorized) printf 'gh: Bad credentials (HTTP 401)\n' >&2; exit 1;;
      malformed) printf 'not json\n';;
      available) printf '{"id":42}\n';;
    esac;;
  repos/example/source/actions/workflows/agent-canon-static-gates.yml)
    printf '{"id":19,"path":".github/workflows/agent-canon-static-gates.yml"}\n';;
  repos/example/source/actions/artifacts\?*) printf '{"artifacts":[]}\n';;
  *) exit 2;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o700)).unwrap();
        fs::create_dir_all(canon.join("bootstrap/host")).unwrap();
        fs::write(
            canon.join("bootstrap/host/manifest.toml"),
            include_bytes!("../../../../../bootstrap/host/manifest.toml"),
        )
        .unwrap();
        let mut sync = Command::new(NATIVE);
        sync.args(["runtime-log-archive-git", "--source-root"])
            .arg(&source)
            .arg("--canon-root")
            .arg(&canon)
            .arg("--archive-root")
            .arg(&archive)
            .arg("--runtime-root")
            .arg(&runtime)
            .arg("--remote")
            .arg(&remote)
            .args(["sync", "--include-main-evals"])
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    tools.display(),
                    std::env::var("PATH").unwrap_or_default()
                ),
            )
            .env("GH_CALLS", &calls)
            .env("GH_RESPONSE", "available");
        let result = sync.output().unwrap();
        assert!(
            result.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .any(|line| line
                == "repos/example/source/actions/workflows/agent-canon-static-gates.yml"));
        fs::write(&calls, "").unwrap();
        let deferred = sync.env("GH_RESPONSE", "unauthorized").output().unwrap();
        assert!(deferred.status.success(), "{deferred:?}");
        assert!(String::from_utf8_lossy(&deferred.stdout).contains("RUNTIME_LOG_ARCHIVE_SYNC=pass"));
        assert!(String::from_utf8_lossy(&deferred.stderr).contains(
            "RUNTIME_LOG_ARCHIVE_MAIN_EVAL_STATUS=deferred code=github_eval_metadata_unavailable"
        ));
        assert_eq!(
            fs::read_to_string(&calls).unwrap(),
            "repos/example/source\n"
        );

        let malformed = sync.env("GH_RESPONSE", "malformed").output().unwrap();
        assert!(!malformed.status.success(), "{malformed:?}");
        assert!(String::from_utf8_lossy(&malformed.stdout).contains("github_eval_metadata_invalid"));
    }

    let status = archive_command(
        &source,
        &canon,
        &archive,
        &runtime,
        remote.to_str().unwrap(),
        &["check-clean", "--porcelain"],
    );
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stdout)
    );
    assert!(
        String::from_utf8_lossy(&status.stdout).contains("RUNTIME_LOG_ARCHIVE_CHECK_CLEAN=pass")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn explicit_parent_binds_the_archive_and_source_to_the_selected_checkout() {
    use std::os::unix::fs::symlink;
    let (tmp, source, canon, archive, runtime) = fixture();
    let parent = tmp.path();
    init_repo(parent);
    let outside = tempfile::tempdir().unwrap();
    let read = |canon: &Path, target: &Path| {
        Command::new(NATIVE)
            .env_remove("AGENT_CANON_ACTIVE_REPOSITORY_ROOT")
            .env("AGENT_CANON_PARENT_ROOT", parent)
            .arg("runtime-log-archive-git")
            .arg("--source-root")
            .arg(&source)
            .arg("--canon-root")
            .arg(canon)
            .arg("--runtime-root")
            .arg(&runtime)
            .arg("--archive-root")
            .arg(target)
            .arg("repo-key")
            .output()
            .unwrap()
    };
    let link = parent.join("log-link");
    symlink(&archive, &link).unwrap();
    assert!(read(&canon, &link).status.success());
    fs::remove_file(&link).unwrap();
    symlink(outside.path(), &link).unwrap();
    let rejected = read(&canon, &link.join("logs"));
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stdout).contains("parent_root_path_rejected"));
    assert!(!outside.path().join("logs").exists());

    init_repo(outside.path());
    assert!(!read(outside.path(), &archive).status.success());
    assert!(!read(&canon, parent).status.success());
}
