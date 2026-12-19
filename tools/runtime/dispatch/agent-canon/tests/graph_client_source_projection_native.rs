// @dependency-start
// contract test
// responsibility Replays frozen source-graph projections at the native CLI boundary.
// upstream implementation ../src/source_dependency_graph.rs owns source-only graph projections
// upstream reference ../../../../../tests/fixtures/source_dependency_projection/python_golden.json supplies the frozen CLI oracle
// @dependency-end

//! Native CLI regression against the archived projection oracle.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Component, Path},
    process::Command,
};

#[test]
fn native_cli_keeps_frozen_source_query_context_and_export() {
    let raw = include_bytes!(
        "../../../../../tests/fixtures/source_dependency_projection/python_golden.json"
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(raw)),
        "fabfc4a93967e32c4c00c7c732340dc2e437683b45a0985993706ee2da21f119"
    );
    let corpus: Value = serde_json::from_slice(raw).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let cli = env!("CARGO_BIN_EXE_agent-canon");
    for (name, encoded) in corpus["input_files_base64"].as_object().unwrap() {
        assert!(Path::new(name)
            .components()
            .all(|part| matches!(part, Component::Normal(_))));
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, STANDARD.decode(encoded.as_str().unwrap()).unwrap()).unwrap();
    }
    for case in corpus["cases"].as_array().unwrap() {
        let op = case["operation"].as_str().unwrap();
        let mut command = Command::new(cli);
        command
            .args(["graph-client", op, "--root"])
            .arg(root)
            .args(["--format", "json"]);
        if let Some(path) = case["path"].as_str().filter(|path| !path.is_empty()) {
            command.args(["--path", path]);
        }
        if op == "query" {
            command.args([
                "--relation",
                "dependency",
                "--direction",
                "both",
                "--depth",
                "0",
                "--all",
            ]);
        }
        let result = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(
            result.status.success(),
            case["accepted"].as_bool().unwrap(),
            "{op}: {stderr}"
        );
        if result.status.success() {
            assert_eq!(
                serde_json::from_slice::<Value>(&result.stdout).unwrap(),
                case["output"]
            );
        } else {
            let detail = stderr.trim();
            assert_eq!(
                detail
                    .strip_prefix("GRAPH_CLIENT=fail reason=")
                    .unwrap_or(detail),
                case["error"].as_str().unwrap()
            );
        }
    }
    let edges = root.join("projection/edges.tsv");
    let manifests = root.join("projection/manifests.txt");
    let result = Command::new(cli)
        .args(["source-dependency-graph", "--root"])
        .arg(root)
        .arg("--edges-out")
        .arg(&edges)
        .arg("--manifests-out")
        .arg(&manifests)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let expected = &corpus["export"];
    assert_eq!(expected["accepted"], true);
    for (path, key) in [(edges, "edges_base64"), (manifests, "manifests_base64")] {
        assert_eq!(
            fs::read(path).unwrap(),
            STANDARD.decode(expected[key].as_str().unwrap()).unwrap()
        );
    }
}
