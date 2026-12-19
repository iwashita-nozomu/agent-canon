// @dependency-start
// contract test
// responsibility Exercises the native catalog snapshot and OOP rule inventory at their CLI boundary.
// upstream implementation ../src/surface_manifest.rs owns the runtime snapshot
// upstream implementation ../src/rule_inventory.rs owns the OOP rule inventory
// @dependency-end

use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
}

fn run(command: &str, root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .arg(command)
        .arg("--root")
        .arg(root)
        .args(args)
        .env("PATH", "")
        .env_remove("AGENT_CANON_SOURCE_ROOT")
        .output()
        .unwrap()
}

fn json_output(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn runtime_snapshot_requires_no_python_and_keeps_projection_owners() {
    let payload = json_output(run("surface-manifest", root(), &["normalized-snapshot"]));
    assert_eq!(payload["schema"], "agent-canon.surface-manifest.v2");
    assert_eq!(payload["prefix"], ".");
    assert!(!payload["entries"].as_array().unwrap().is_empty());
    let projections = payload["generated_projections"].as_array().unwrap();
    assert!(!projections.is_empty());
    assert!(projections
        .windows(2)
        .all(|pair| { pair[0]["path"].as_str().unwrap() < pair[1]["path"].as_str().unwrap() }));
    for row in projections {
        assert_eq!(row["projection_producer"], "agent-canon-bootstrap");
        assert!(root().join(row["source"].as_str().unwrap()).is_file());
    }
}

#[test]
fn oop_inventory_resolves_checkout_and_rejects_missing_policy() {
    let python = "oop-python-rule-inventory";
    let output = run(python, root(), &[]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("OOP_PYTHON_RULE_INVENTORY=pass"));
    assert!(text.contains("resolved="));

    let payload = json_output(run("oop-cpp-rule-inventory", root(), &["--format", "json"]));
    assert_eq!(payload["status"], "pass");
    assert!(payload["missing"].as_array().unwrap().is_empty());
    let rows = payload["entries"].as_array().unwrap();
    let mut paths = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for row in rows {
        let path = row["path"].as_str().unwrap();
        let resolved = row["resolved_path"].as_str().unwrap().replace('\\', "/");
        kinds.insert(row["kind"].as_str().unwrap());
        assert!(paths.insert(path), "duplicate inventory path: {path}");
        assert_eq!(row["exists"], true);
        assert!(resolved == path || resolved == format!("vendor/agent-canon/{path}"));
        assert!(root().join(&resolved).is_file(), "{resolved}");
    }
    assert!(BTreeSet::from(["policy", "tool", "document", "reviewer", "test"]).is_subset(&kinds));

    let empty = tempfile::tempdir().unwrap();
    let failure = run(python, empty.path(), &[]);
    let text = String::from_utf8(failure.stdout).unwrap();
    assert_eq!(failure.status.code(), Some(1));
    assert!(text.contains("OOP_PYTHON_RULE_INVENTORY=fail"));
    assert!(text.lines().any(|line| {
        line.strip_prefix("OOP_PYTHON_RULE_INVENTORY_MISSING=")
            .and_then(|value| value.parse::<usize>().ok())
            .is_some_and(|n| n > 0)
    }));
}
