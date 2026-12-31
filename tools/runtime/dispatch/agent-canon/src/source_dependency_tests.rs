use crate::graph_client::GraphClient;
use crate::source_dependency_graph;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::process::Command;

const EXPECTED_FINGERPRINT: &str =
    "02a830e74510195b5f7008ce5ccc6eebf6db1361b482185a7d0fc23919e2d83d";

struct Fixture(tempfile::TempDir);

impl Fixture {
    fn new() -> Self {
        Self(tempfile::tempdir().expect("fixture root must be created"))
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.root().join(relative);
        fs::create_dir_all(path.parent().expect("fixture file has a parent"))
            .expect("fixture parent must be created");
        fs::write(path, text).expect("fixture source must be written");
    }

    fn add_skill_owner(&self) {
        self.write(
            "agents/skills/catalog.yaml",
            "skill_families:\n  - id: example\n    canonical_doc: agents/skills/example.md\n    shim: .codex/personal/skills/example/SKILL.md\n",
        );
        self.write("agents/skills/example.md", "Canonical skill owner.\n");
    }

    fn track_all(&self) {
        let init = Command::new("git")
            .arg("-C")
            .arg(self.root())
            .args(["init", "-q"])
            .status()
            .expect("git init must run");
        assert!(init.success(), "git init must succeed");
        let add = Command::new("git")
            .arg("-C")
            .arg(self.root())
            .args(["add", "--", "."])
            .status()
            .expect("git add must run");
        assert!(add.success(), "git add must succeed");
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn oracle_id(prefix: &str, values: &[Value]) -> String {
    let mut record = vec![Value::String(prefix.to_string())];
    record.extend_from_slice(values);
    format!(
        "{prefix}:{}",
        sha256_hex(
            &serde_json::to_vec(&Value::Array(record)).expect("oracle JSON is serializable")
        )
    )
}

fn expected_edge(
    source: &str,
    direction: &str,
    kind: &str,
    target: &str,
    reason: &str,
    line: usize,
) -> source_dependency_graph::SourceDependencyEdge {
    source_dependency_graph::SourceDependencyEdge {
        source: source.into(),
        direction: direction.into(),
        kind: kind.into(),
        target: target.into(),
        reason: reason.into(),
        line,
    }
}

fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.add_skill_owner();
    fixture.write("documents/architecture.md", "Architecture source.\n");
    fixture.write("documents/user_guide.md", "User documentation.\n");
    fixture.write(
        "documents/consumer.md",
        "<!--\n@dependency-start\nupstream design architecture.md architecture context\ndownstream reference user_guide.md reader documentation\ndownstream implementation ../.codex/personal/skills/*/SKILL.md canonical skill owner\n@dependency-end\n-->\nConsumer source.\n",
    );
    fixture.track_all();
    fixture
}

fn graph_client_fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.add_skill_owner();
    fixture.write(
        "documents/design/parent.md",
        "<!--\n@dependency-start\ncontract design\nresponsibility Defines the parent contract.\ndownstream design feature.md specializes the parent\n@dependency-end\n-->\n# Parent\n",
    );
    fixture.write(
        "documents/design/feature.md",
        "<!--\n@dependency-start\ncontract design\nresponsibility Defines the feature contract.\nupstream design parent.md inherits the parent contract\nupstream reference ../notes/source-evidence.md records non-authoritative context\ndownstream implementation ../../tools/feature.py implements the feature\n@dependency-end\n-->\n# Feature\n",
    );
    fixture.write(
        "documents/notes/source-evidence.md",
        "# Source evidence\n\nThis note is supporting context, not a design owner.\n",
    );
    fixture.write(
        "tools/feature.py",
        "# @dependency-start\n# contract tool\n# responsibility Implements the feature contract.\n# upstream design ../documents/design/feature.md feature design\n# @dependency-end\ndef feature() -> None:\n    pass\n",
    );
    fixture
}

#[test]
fn tracked_source_projection_has_stable_ids_hash_context_and_review_outputs() {
    let fixture = fixture();
    let root = fixture.root();
    let edges = source_dependency_graph::dependency_edges(root).unwrap();
    let expected_edges = vec![
        expected_edge(
            "documents/consumer.md",
            "downstream",
            "implementation",
            "agents/skills/example.md",
            "canonical skill owner",
            5,
        ),
        expected_edge(
            "documents/consumer.md",
            "downstream",
            "reference",
            "documents/user_guide.md",
            "reader documentation",
            4,
        ),
        expected_edge(
            "documents/consumer.md",
            "upstream",
            "design",
            "documents/architecture.md",
            "architecture context",
            3,
        ),
    ];
    assert_eq!(edges, expected_edges);

    let expected_nodes: Vec<Value> = expected_edges
        .iter()
        .flat_map(|edge| [edge.source.as_str(), edge.target.as_str()])
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|path| json!({"id": oracle_id("node", &[json!(path)]), "path": path}))
        .collect();
    let expected_fact_ids = expected_edges
        .iter()
        .map(|edge| {
            oracle_id(
                "dependency",
                &[
                    json!(&edge.source),
                    json!(&edge.direction),
                    json!(&edge.kind),
                    json!(&edge.target),
                    json!(&edge.reason),
                    json!(edge.line),
                ],
            )
        })
        .collect::<Vec<_>>();
    let projection = source_dependency_graph::build_dependency_projection(root).unwrap();
    assert_eq!(projection.nodes, expected_nodes);
    assert_eq!(
        projection
            .facts
            .iter()
            .map(|fact| fact["id"].as_str().expect("dependency id is text"))
            .collect::<Vec<_>>(),
        expected_fact_ids
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    assert_eq!(projection.fingerprint, EXPECTED_FINGERPRINT);
    assert_eq!(projection.payload()["projection"], "tracked-source");

    let context =
        source_dependency_graph::build_context_projection(root, "documents/consumer.md", 1)
            .unwrap();
    assert_eq!(context.resolved_path, "documents/consumer.md");
    assert_eq!(context.snapshot_commit, "working-tree");
    assert_eq!(
        context.content_sha256,
        sha256_hex(
            fs::read(root.join("documents/consumer.md"))
                .unwrap()
                .as_slice()
        )
    );
    let expected_evidence = expected_edges
        .iter()
        .flat_map(|edge| [edge.source.clone(), edge.target.clone()])
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(context.evidence_paths, expected_evidence);
    let expected_parents = expected_edges
        .iter()
        .filter(|edge| edge.direction == "upstream" && edge.kind == "design")
        .map(|edge| edge.target.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(context.parent_paths, expected_parents);
    assert_eq!(context.fingerprint, EXPECTED_FINGERPRINT);
    assert_eq!(context.payload()["projection"], "tracked-source");
    assert!(
        source_dependency_graph::build_context_projection(root, "documents/consumer.md", -1)
            .unwrap_err()
            .to_string()
            .contains("context depth must be non-negative")
    );

    let edges_out = root.join("scratch/review/edges.tsv");
    let manifests_out = root.join("scratch/review/manifests.txt");
    source_dependency_graph::write_review_projection(root, &edges_out, &manifests_out).unwrap();
    assert_eq!(
        fs::read_to_string(edges_out).unwrap(),
        "downstream\timplementation\tdocuments/consumer.md\tagents/skills/example.md\ndownstream\treference\tdocuments/consumer.md\tdocuments/user_guide.md\nupstream\tdesign\tdocuments/consumer.md\tdocuments/architecture.md\n"
    );
    assert_eq!(
        fs::read_to_string(manifests_out).unwrap(),
        "documents/consumer.md\n"
    );
    assert!(!root.join(".agent-canon").exists());
}

#[test]
fn source_selection_and_header_failures_match_the_review_contract() {
    let fixture = fixture();
    let root = fixture.root();
    assert!(source_dependency_graph::is_text_source("docs/README.MD"));
    assert!(!source_dependency_graph::is_text_source(
        "reports/review.md"
    ));
    assert!(source_dependency_graph::source_paths(root)
        .unwrap()
        .contains(&"documents/consumer.md".to_string()));

    fixture.write(
        "documents/duplicate.md",
        "# @dependency-start\n# @dependency-start\n# @dependency-end\n",
    );
    assert_eq!(
        source_dependency_graph::parse_manifest_document(root, "documents/duplicate.md")
            .unwrap_err()
            .to_string(),
        "documents/duplicate.md:2: duplicate @dependency-start"
    );

    fixture.write("lib.rs", "Shared implementation.\n");
    fixture.write(
        "tools/component.rs",
        "// @dependency-start\n// upstream implementation ../lib.rs support  with spaces,\n// @dependency-end\n",
    );
    assert_eq!(
        source_dependency_graph::parse_manifest_edges(root, "tools/component.rs").unwrap(),
        vec![expected_edge(
            "tools/component.rs",
            "upstream",
            "implementation",
            "lib.rs",
            "support  with spaces",
            2,
        )]
    );
    assert_eq!(
        source_dependency_graph::resolve_source_dependency_targets(
            root,
            Path::new("tools/component.rs"),
            "../lib.rs",
        )
        .unwrap(),
        vec!["lib.rs"]
    );

    fixture.write(
        "documents/invalid_kind.md",
        "<!--\n@dependency-start\nupstream invalid architecture.md invalid kind\n@dependency-end\n-->\n",
    );
    assert_eq!(
        source_dependency_graph::parse_manifest_document(root, "documents/invalid_kind.md")
            .unwrap_err()
            .to_string(),
        "documents/invalid_kind.md:3: invalid dependency kind: invalid"
    );

    fixture.write(
        "documents/escape.md",
        "<!--\n@dependency-start\nupstream design ../../outside.md must stay in root\n@dependency-end\n-->\n",
    );
    let error = source_dependency_graph::parse_manifest_document(root, "documents/escape.md")
        .unwrap_err()
        .to_string();
    assert!(error.starts_with("path escapes repository root: "));

    let after_header = format!(
        "{}@dependency-start\n@dependency-end\n",
        "# filler\n".repeat(80)
    );
    fixture.write("documents/after_header.md", &after_header);
    let document =
        source_dependency_graph::parse_manifest_document(root, "documents/after_header.md")
            .unwrap();
    assert!(!document.manifest_present);
    assert!(document.edges.is_empty());
}

#[test]
fn graph_client_dependency_query_and_context_use_source_without_runtime_state() {
    let fixture = graph_client_fixture();
    let client = GraphClient::new(fixture.root()).unwrap();

    let response = client.query(None, "dependency", "both", 0, true).unwrap();
    assert_eq!(response.status, "fresh");
    assert_eq!(response.payload["projection"], "tracked-source");
    let facts = response.dependency_facts().unwrap();
    assert!(facts.len() >= 4);

    let context = client.context("documents/design/feature.md").unwrap();
    let identity = context.source_identity().unwrap().unwrap();
    assert_eq!(identity.source_path, "documents/design/feature.md");
    assert_eq!(identity.content_sha256.len(), 64);
    assert_eq!(
        context.payload["parent_paths"],
        json!(["documents/design/parent.md"])
    );
    assert_eq!(
        context.payload["evidence_paths"],
        json!([
            "documents/design/feature.md",
            "documents/design/parent.md",
            "documents/notes/source-evidence.md",
            "tools/feature.py"
        ])
    );
    assert!(!fixture.root().join(".agent-canon").exists());
}

#[test]
fn graph_client_source_query_fails_closed_on_escape_and_relation_errors() {
    let fixture = graph_client_fixture();
    fixture.write(
        "tools/escape.py",
        "# @dependency-start\n# contract tool\n# responsibility Tests source containment.\n# upstream design ../../outside.md escapes the root\n# @dependency-end\n",
    );
    let client = GraphClient::new(fixture.root()).unwrap();
    let error = client
        .query(None, "dependency", "both", 0, true)
        .unwrap_err()
        .to_string();
    assert!(error.contains("source dependency projection failed"));
    assert!(error.contains("escapes repository root"));
    assert!(client
        .query(None, "citation", "both", 0, true)
        .unwrap_err()
        .to_string()
        .contains("unsupported graph relation: citation"));
}

#[test]
fn graph_client_generated_skill_views_resolve_to_catalog_owners() {
    let fixture = Fixture::new();
    fixture.write(
        "agents/skills/catalog.yaml",
        "skill_families:\n  - id: alpha\n    canonical_doc: agents/skills/alpha.md\n    shim: .codex/personal/skills/alpha/SKILL.md\n  - id: beta\n    canonical_doc: agents/skills/beta.md\n    shim: .codex/personal/skills/beta/SKILL.md\n",
    );
    fixture.write("agents/skills/alpha.md", "Canonical alpha skill.\n");
    fixture.write("agents/skills/beta.md", "Canonical beta skill.\n");
    fixture.write(
        "tools/consumer.py",
        "# @dependency-start\n# contract tool\n# responsibility References generated skill views.\n# downstream implementation ../.codex/personal/skills/alpha/SKILL.md exact owner view\n# downstream reference ../.codex/personal/skills/*/SKILL.md all catalog owner views\n# @dependency-end\n",
    );
    let client = GraphClient::new(fixture.root()).unwrap();
    let response = client.query(None, "dependency", "both", 0, true).unwrap();
    let facts = response.dependency_facts().unwrap();
    let consumer_facts: Vec<_> = facts
        .iter()
        .filter(|fact| fact.source == "tools/consumer.py")
        .collect();
    assert_eq!(consumer_facts.len(), 3);
    assert_eq!(
        consumer_facts
            .iter()
            .map(|fact| fact.target.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from(["agents/skills/alpha.md", "agents/skills/beta.md"])
    );
    let context = client
        .context(".codex/personal/skills/alpha/SKILL.md")
        .unwrap();
    assert_eq!(
        context.source_identity().unwrap().unwrap().source_path,
        "agents/skills/alpha.md"
    );
    assert!(!fixture.root().join(".codex").exists());
}

#[test]
fn graph_client_rejects_unknown_and_unmatched_generated_skill_views() {
    let fixture = Fixture::new();
    fixture.add_skill_owner();
    let client = GraphClient::new(fixture.root()).unwrap();
    for (target, expected) in [
        (
            "../.codex/personal/skills/removed/SKILL.md",
            "unknown generated skill view",
        ),
        (
            "../.codex/personal/skills/missing-*/SKILL.md",
            "unknown generated skill view",
        ),
    ] {
        fixture.write(
            "tools/consumer.py",
            &format!(
                "# @dependency-start\n# contract tool\n# responsibility References a generated view.\n# downstream implementation {target} stale generated view\n# @dependency-end\n"
            ),
        );
        let error = client
            .query(None, "dependency", "both", 0, true)
            .unwrap_err()
            .to_string();
        assert!(error.contains("source dependency projection failed"));
        assert!(error.contains(expected));
    }
}

#[test]
fn graph_client_source_query_preserves_cycle_edges_without_persisted_state() {
    let fixture = Fixture::new();
    fixture.write(
        "a.md",
        "<!--\n@dependency-start\ndownstream design b.md forms first edge\n@dependency-end\n-->\n",
    );
    fixture.write(
        "b.md",
        "<!--\n@dependency-start\ndownstream design a.md forms return edge\n@dependency-end\n-->\n",
    );
    let client = GraphClient::new(fixture.root()).unwrap();
    let response = client.query(None, "dependency", "both", 0, true).unwrap();
    let edges = response
        .dependency_facts()
        .unwrap()
        .into_iter()
        .map(|fact| (fact.source, fact.target))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        edges,
        std::collections::BTreeSet::from([
            ("a.md".to_string(), "b.md".to_string()),
            ("b.md".to_string(), "a.md".to_string()),
        ])
    );
    assert!(!fixture.root().join(".agent-canon").exists());
}
