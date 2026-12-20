// @dependency-start
// contract test
// responsibility Preserves status CLI help and input rejection before external execution.
// upstream implementation ../src/github_status_lifecycle.rs status lifecycle CLI
// @dependency-end

use std::process::Command;

#[test]
fn status_lifecycle_help_exposes_required_inputs() {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["github-status-lifecycle", "--help"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    for option in [
        "--repo",
        "--issue",
        "--facts-json",
        "--comment-body-file",
        "--comment-id",
    ] {
        assert!(text.contains(option), "{option}: {text}");
    }
}

#[test]
fn invalid_status_lifecycle_inputs_fail_before_provider_execution() {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["github-status-lifecycle", "--unknown"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage:"));
}
