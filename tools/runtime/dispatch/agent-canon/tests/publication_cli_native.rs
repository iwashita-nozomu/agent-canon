// @dependency-start
// contract test
// responsibility Preserves status and wiki publication CLI help and input rejection before external execution.
// upstream implementation ../src/github_status_lifecycle.rs status lifecycle CLI
// upstream implementation ../src/wiki_publish.rs wiki publication CLI
// @dependency-end

use std::process::Command;

#[test]
fn publication_help_exposes_required_inputs() {
    for (command, options) in [
        (
            "github-status-lifecycle",
            vec![
                "--repo",
                "--issue",
                "--facts-json",
                "--comment-body-file",
                "--comment-id",
            ],
        ),
        (
            "wiki-publish",
            vec![
                "--wiki-root",
                "--source-root",
                "--source-commit",
                "--writer",
                "--reviewer",
                "--expected-page-set-digest",
            ],
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
            .args([command, "--help"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let text = String::from_utf8_lossy(&output.stdout);
        for option in options {
            assert!(text.contains(option), "{command}: {option}: {text}");
        }
    }
}

#[test]
fn invalid_publication_inputs_fail_before_provider_execution() {
    for (args, expected) in [
        (vec!["github-status-lifecycle", "--unknown"], "usage:"),
        (vec!["wiki-publish"], "--wiki-root"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
}
