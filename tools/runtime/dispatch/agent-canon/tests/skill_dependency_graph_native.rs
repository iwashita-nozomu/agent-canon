// @dependency-start
// contract test
// responsibility Checks the native skill/dependency graph against the independently generated JSON and Mermaid artifacts.
// upstream implementation ../src/catalog/skill_dependency_graph.rs owns graph identity and actual Mermaid readback
// upstream design ../../../../../documents/design/skill-tool-invocation-graph.md defines the graph and checker contract
// upstream implementation ../../../../../tests/fixtures/skill_dependency_graph/expected.json records the independent semantic oracle
// @dependency-end

use agent_canon::catalog::skill_dependency_graph::{build_graph, check_artifacts, GRAPH_SCHEMA};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXPECTED: &str =
    include_str!("../../../../../tests/fixtures/skill_dependency_graph/expected.json");
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("crate is nested under the repository root")
        .to_path_buf()
}

#[test]
fn native_checker_matches_the_independent_v2_semantic_oracle() {
    let root = repository_root();
    let expected: Value = serde_json::from_str(EXPECTED).expect("parse fixture oracle");
    assert_eq!(expected["schema"].as_str(), Some(GRAPH_SCHEMA));
    assert_eq!(expected["version"].as_u64(), Some(2));
    let summary = check_artifacts(&root, None).expect("validate generated graph artifacts");
    assert_eq!(
        summary.skill_count,
        expected["skill_count"].as_u64().unwrap() as usize
    );
    assert_eq!(
        summary.command_count,
        expected["command_count"].as_u64().unwrap() as usize
    );
    assert_eq!(
        summary.tool_count,
        expected["tool_count"].as_u64().unwrap() as usize
    );
    assert_eq!(
        summary.edge_count,
        expected["edge_count"].as_u64().unwrap() as usize
    );
    let graph = build_graph(&root).expect("build graph from source");
    let skill_oracle = &expected["semantic_oracle"]["skill_node"];
    let skill = graph["skills"]
        .as_array()
        .expect("graph skills are an array")
        .iter()
        .find(|skill| skill["ref"]["id"] == skill_oracle["id"])
        .expect("graph contains the selected skill node");
    assert_eq!(skill["kind"], skill_oracle["kind"]);
    assert_eq!(skill["display_label"], skill_oracle["display_label"]);

    let identity = graph["identity_records"]
        .as_array()
        .expect("graph identity records are an array")
        .iter()
        .find(|record| record["id"] == skill_oracle["id"])
        .expect("graph contains the selected skill identity");
    assert_eq!(
        identity["canonical_payload"]["canonical_doc"],
        skill_oracle["canonical_doc"]
    );
    assert_eq!(identity["canonical_payload"]["shim"], skill_oracle["shim"]);

    let edge_oracle = &expected["semantic_oracle"]["routing_edge"];
    let edge = graph["edges"]
        .as_array()
        .expect("graph edges are an array")
        .iter()
        .find(|edge| {
            edge["source_ref"]["id"] == edge_oracle["source"]
                && edge["target_ref"]["id"] == edge_oracle["target"]
        })
        .expect("graph contains the selected routing edge");
    assert_eq!(edge["display_label"], edge_oracle["relation"]);
}

#[test]
fn actual_mermaid_node_removal_fails_even_when_readback_comments_remain() {
    let source = repository_root();
    let temp = tempfile::tempdir().expect("create external graph runtime");
    let runtime = temp.path().canonicalize().unwrap();
    let status = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["skill-dependency-map", "graph", "--root"])
        .arg(&source)
        .arg("--runtime-root")
        .arg(&runtime)
        .status()
        .unwrap();
    assert!(status.success());
    let path = runtime.join("graphs/skill-dependency-graph.md");
    check_artifacts(&source, Some(&path)).expect("validate the saved pair");
    let original = fs::read_to_string(&path).expect("read copied Mermaid artifact");
    let node_line = original
        .lines()
        .find(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("n_skill_dependency_design[")
        })
        .expect("find actual dependency-design node");
    let edited = original.replacen(&format!("{node_line}\n"), "", 1);
    fs::write(&path, edited).expect("remove actual Mermaid node");

    let error = check_artifacts(&source, Some(&path)).expect_err("reject edited Mermaid syntax");
    assert!(error.contains("readback:mermaid_readback_actual_node_order_or_digest_mismatch"));
    assert!(error.contains("mermaid:edited-or-stale"));
}
