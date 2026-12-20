// @dependency-start
// contract test
// responsibility Exercises the native catalog snapshot through the CLI.
// upstream implementation ../src/surface_manifest.rs owns the runtime snapshot
// @dependency-end

use serde_json::Value;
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
