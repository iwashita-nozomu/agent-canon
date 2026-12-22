// @dependency-start
// contract test
// responsibility Exercises the document-inventory contract through the native CLI.
// upstream implementation ../src/structured_analysis.rs owns document inventory
// @dependency-end

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(root: &Path, command: &[&str], args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(command)
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("AGENT_CANON_SOURCE_ROOT")
        .output()
        .unwrap()
}

fn put(root: &Path, name: &str, body: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn document_inventory_blocks_duplicates_not_missing_headers() {
    let temp = tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap();
    let root = temp.path().join("repo");
    let runtime = temp.path().join("runtime");
    let command = ["structured-analysis", "document-inventory"];
    let strict = [
        "--runtime-root",
        runtime.to_str().unwrap(),
        "--fail-on-findings",
    ];
    put(&root, "documents/missing-header.md", "# Missing\n");
    let clean = run(&root, &command, &strict);
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(
        String::from_utf8_lossy(&clean.stdout).contains("STRUCTURED_ANALYSIS_DOCUMENT_FINDINGS=0")
    );

    for name in ["duplicate-a.md", "duplicate-b.md"] {
        put(&root, &format!("documents/{name}"), "# Duplicate\n");
    }
    let blocked = run(&root, &command, &strict);
    assert_eq!(blocked.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&blocked.stdout).contains("duplicate_heading_candidate"));

    let eval = "agents/evals/results/skill-workflow-prompt/skill-eval-test-fail-example.md";
    put(&root, eval, "# Eval Result\n");
    let json = runtime.join("inventory.json");
    let markdown = runtime.join("inventory.md");
    let saved = run(
        &root,
        &command,
        &[
            strict[0],
            strict[1],
            "--json-out",
            json.to_str().unwrap(),
            "--markdown-out",
            markdown.to_str().unwrap(),
        ],
    );
    assert!(
        saved.status.success(),
        "{}",
        String::from_utf8_lossy(&saved.stderr)
    );
    assert!(String::from_utf8_lossy(&saved.stdout)
        .contains("STRUCTURED_ANALYSIS_DOCUMENT_INVENTORY=pass"));
    let report: Value = serde_json::from_slice(&fs::read(json).unwrap()).unwrap();
    let findings = report["findings"].as_array().unwrap();
    let has = |path: &str, kind: &str| {
        findings
            .iter()
            .any(|entry| entry["path"] == path && entry["kind"] == kind)
    };
    assert!(has(eval, "accumulated_eval_result"));
    assert!(has(
        "documents/duplicate-b.md",
        "duplicate_heading_candidate"
    ));
    assert!(!has(
        "documents/missing-header.md",
        "missing_dependency_manifest"
    ));
    assert!(fs::read_to_string(markdown)
        .unwrap()
        .contains("Non-Canonical Document Inventory"));
}
