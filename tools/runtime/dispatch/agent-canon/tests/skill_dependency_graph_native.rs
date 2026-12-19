// @dependency-start
// contract test
// responsibility Checks the native skill/dependency graph against the independently generated JSON and Mermaid artifacts.
// upstream implementation ../src/catalog/skill_dependency_graph.rs owns graph identity and actual Mermaid readback
// upstream design ../../../../../documents/design/skill-tool-invocation-graph.md defines the graph and checker contract
// upstream design ../../../../../agents/skills/catalog.yaml declares public skill identities
// upstream design ../../../../../agents/skills/skill-dependencies.yaml declares graph edges
// @dependency-end

use agent_canon::catalog::skill_dependency_graph::{build_graph, check_artifacts, GRAPH_SCHEMA};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use yaml_rust2::{Yaml, YamlLoader};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("crate is nested under the repository root")
        .to_path_buf()
}

fn read_yaml(root: &Path, path: &str) -> Yaml {
    let text = fs::read_to_string(root.join(path)).expect("read graph registry");
    YamlLoader::load_from_str(&text)
        .expect("parse graph registry")
        .remove(0)
}

fn skill_ref(skill: &str) -> String {
    format!("skill:{skill}")
}

#[test]
fn native_graph_matches_the_public_skill_registries() {
    let root = repository_root();
    let graph = build_graph(&root).expect("build graph from source");
    assert_eq!(graph["schema"].as_str(), Some(GRAPH_SCHEMA));
    assert_eq!(graph["version"].as_u64(), Some(2));

    let catalog = read_yaml(&root, "agents/skills/catalog.yaml");
    let expected_skills = catalog["skill_families"]
        .as_vec()
        .unwrap()
        .iter()
        .map(|item| {
            let id = skill_ref(item["id"].as_str().unwrap());
            let paths = (
                item["canonical_doc"].as_str().unwrap(),
                item["shim"].as_str().unwrap(),
            );
            (id, paths)
        })
        .collect::<BTreeMap<_, _>>();
    let records = graph["identity_records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (item["id"].as_str().unwrap(), &item["canonical_payload"]))
        .collect::<BTreeMap<_, _>>();
    let mut actual_skills = BTreeMap::new();
    for skill in graph["skills"].as_array().unwrap() {
        let id = skill["ref"]["id"].as_str().unwrap();
        assert_eq!(skill["kind"].as_str(), Some("skill"));
        assert_eq!(skill["display_label"].as_str(), id.strip_prefix("skill:"));
        let payload = records[id];
        let paths = (
            payload["canonical_doc"].as_str().unwrap(),
            payload["shim"].as_str().unwrap(),
        );
        assert!(
            actual_skills.insert(id.to_owned(), paths).is_none(),
            "duplicate skill: {id}"
        );
    }
    assert_eq!(actual_skills, expected_skills);

    let dependencies = read_yaml(&root, "agents/skills/skill-dependencies.yaml");
    let mut expected_edges = Vec::new();
    let mut parallel = BTreeSet::new();
    for (skill, rule) in dependencies["skill_dependencies"].as_hash().unwrap() {
        let from = skill.as_str().unwrap();
        for (field, kind, reverse) in [
            ("required_prerequisites", "prerequisite", true),
            ("successors", "successor", false),
            ("routing_candidates", "routing", false),
        ] {
            for item in rule[field].as_vec().unwrap() {
                let to = item.as_str().unwrap();
                let (source, target) = if reverse { (to, from) } else { (from, to) };
                expected_edges.push((kind, skill_ref(source), skill_ref(target)));
            }
        }
        for order in rule["order_constraints"].as_vec().unwrap() {
            expected_edges.push((
                "order",
                skill_ref(order["before"].as_str().unwrap()),
                skill_ref(order["after"].as_str().unwrap()),
            ));
        }
        for other in rule["parallel_independent"].as_vec().unwrap() {
            let to = other.as_str().unwrap();
            parallel.insert((from.min(to), from.max(to)));
        }
    }
    expected_edges.extend(
        parallel
            .into_iter()
            .map(|(from, to)| ("parallel", skill_ref(from), skill_ref(to))),
    );
    let mut actual_edges = graph["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| {
            (
                edge["display_label"].as_str().unwrap(),
                edge["source_ref"]["id"].as_str().unwrap().to_owned(),
                edge["target_ref"]["id"].as_str().unwrap().to_owned(),
            )
        })
        .collect::<Vec<_>>();
    actual_edges.sort_unstable();
    expected_edges.sort_unstable();
    assert_eq!(actual_edges, expected_edges);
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
            trimmed.starts_with("n_skill_") && trimmed.contains('[')
        })
        .expect("find an actual skill node");
    let edited = original.replacen(&format!("{node_line}\n"), "", 1);
    fs::write(&path, edited).expect("remove actual Mermaid node");

    let error = check_artifacts(&source, Some(&path)).expect_err("reject edited Mermaid syntax");
    assert!(error.contains("readback:mermaid_readback_actual_node_order_or_digest_mismatch"));
    assert!(error.contains("mermaid:edited-or-stale"));
}
