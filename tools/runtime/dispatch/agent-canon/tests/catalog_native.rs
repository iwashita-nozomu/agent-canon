// @dependency-start
// contract test
// responsibility Verifies native catalog validation, lexical path policy, route records, and source-span behavior.
// upstream implementation ../src/catalog/mod.rs native catalog core under test
// @dependency-end

use agent_canon::catalog;

use catalog::skill_routes::{build_capability_index, load_skill_route_rules};
use catalog::tool_catalog::{check_tool_docs_manifest, render_json, validate_catalog};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use yaml_rust2::YamlLoader;

#[test]
fn capability_index_owns_independent_catalog_values() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).unwrap();
    let mut rules = load_skill_route_rules(root).unwrap();
    let index = build_capability_index(&rules);
    let rule = rules.iter_mut().find(|rule| !rule.capabilities.is_empty()).unwrap();
    let original = rule.clone();
    rule.related_skills.clear();
    rule.capabilities.clear();
    assert_eq!(index.rules_by_skill.get(&original.skill), Some(&original));
    assert_eq!(
        index.routes.get(&original.capabilities[0].capability_id),
        original.capabilities.first()
    );
}

struct TempRoot(tempfile::TempDir);

impl TempRoot {
    fn write(&self, relative: &str, text: &str) {
        let path = self.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn path(&self) -> &Path {
        self.0.path()
    }
}

fn run_native_cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["tool-catalog", "--root"])
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

fn valid_tool_catalog_root() -> TempRoot {
    let root = TempRoot(tempfile::tempdir().unwrap());
    root.write(
        "tools/catalog.yaml",
        r#"version: 1
families:
  core:
    audience: operators
    placement: repository
status_values: [canonical]
role_values: [checker]
audience_values: [operators]
placement_values: [repository]
entries:
  - id: demo-tool
    path: tools/demo-tool.py
    summary: Demonstration tool.
    family: core
    role: checker
    status: canonical
    public: false
    docs: [documents/tools/demo-tool.md]
    tests: [tests/demo_tool_test.py]
    default_wiring: {ci: false, pr_check: false}
"#,
    );
    root.write("tools/demo-tool.py", "# source\n");
    root.write("documents/tools/demo-tool.md", "# Demo\n");
    root.write("tests/demo_tool_test.py", "# test\n");
    root.write("tools/README.md", "tools/catalog.yaml tool_catalog.rs\n");
    root.write("documents/tools/README.md", "tools/catalog.yaml tool_catalog.rs\n");
    root.write(
        "documents/tools/repo-local-tool-imports.md",
        "tools/catalog.yaml tool_catalog.rs\n",
    );
    root.write(
        "documents/tools/tool-docs.toml",
        r#"# tools/catalog.yaml tool_catalog.rs
catalog_kind = "agent_canon_tool_docs"
classification_values = ["public", "internal", "compat", "retired", "example"]

[[tool]]
id = "demo-tool"
    tool = "tools/demo-tool.py"
doc = "documents/tools/demo-tool.md"
classification = "internal"
"#,
    );
    root
}

#[test]
fn catalog_validation_and_json_report_match_native_records() {
    let root = valid_tool_catalog_root();
    let report = validate_catalog(root.path());
    assert!(report.findings.is_empty(), "{:#?}", report.findings);
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].tool_id, "demo-tool");
    assert_eq!(report.entries[0].audience, "operators");
    assert_eq!(report.entries[0].docs, vec!["documents/tools/demo-tool.md"]);
    let json = render_json(&report, None);
    assert!(json.contains("agent_canon.catalog_bundle.v1"));
    assert!(json.contains("demo-tool"));
}

#[test]
fn catalog_rejects_invalid_metadata_paths_and_wiring() {
    let root = valid_tool_catalog_root();
    let path = "tools/catalog.yaml";
    let original = fs::read_to_string(root.path().join(path)).unwrap();
    let entry = "    status: canonical";
    for (from, to, detail) in [
        ("tools/demo-tool.py", "tools/missing.py", "entry:tools/missing.py:missing-path"),
        (
            entry,
            "    status: canonical\n    audience: 123",
            "entry:tools/demo-tool.py:invalid-audience",
        ),
    ] {
        let changed = original.replacen(from, to, 1);
        assert_ne!(changed, original);
        root.write(path, &changed);
        assert_catalog_finding(root.path(), detail);
    }
    root.write(path, &original);
    root.write("tools/runtime/manifest/uncataloged.py", "# fixture\n");
    root.write(
        "tools/validation/ci/runners/run_all_checks.sh",
        "python3 tools/runtime/manifest/uncataloged.py\n",
    );
    assert_catalog_finding(
        root.path(),
        "default_wiring:tools/runtime/manifest/uncataloged.py:uncataloged-tool-reference",
    );

    let manifest = "documents/tools/tool-docs.toml";
    let docs = fs::read_to_string(root.path().join(manifest)).unwrap();
    root.write("documents/tools/wrong.md", "# Wrong name\n");
    root.write(manifest, &docs.replace("demo-tool.md", "wrong.md"));
    assert_catalog_finding(
        root.path(),
        "tool_docs:documents/tools/wrong.md:tool-doc-name-mismatch",
    );
}

fn assert_catalog_finding(root: &Path, finding: &str) {
    let output = run_native_cli(root, &[]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{finding}: {stdout}");
    assert!(
        stdout.lines().any(|line| line == format!("TOOL_CATALOG_FINDING={finding}")),
        "{finding}: {stdout}"
    );
}

#[test]
fn catalog_loader_rejects_multiple_documents_and_empty_input() {
    let catalog_root = valid_tool_catalog_root();
    let catalog_path = catalog_root.path().join("tools/catalog.yaml");
    let catalog_text = fs::read_to_string(&catalog_path).unwrap();
    catalog_root.write("tools/catalog.yaml", &format!("{catalog_text}---\nversion: 1\n"));
    let catalog_report = validate_catalog(catalog_root.path());
    assert!(catalog_report.findings.iter().any(|finding| {
        finding.check == "catalog"
            && finding.path == "tools/catalog.yaml"
            && finding.detail == "yaml-parse-failed"
    }));

    catalog_root.write("tools/catalog.yaml", "");
    let empty_report = validate_catalog(catalog_root.path());
    assert!(empty_report.findings.iter().any(|finding| {
        finding.path == "tools/catalog.yaml" && finding.detail == "must-parse-as-mapping"
    }));
}

#[test]
fn existing_invalid_utf8_wiring_and_catalog_docs_fail_validation() {
    let root = valid_tool_catalog_root();
    let wiring_path = root.path().join("tools/validation/ci/runners/run_all_checks.sh");
    fs::create_dir_all(wiring_path.parent().unwrap()).unwrap();
    fs::write(&wiring_path, [0xff_u8]).unwrap();
    fs::write(root.path().join("tools/README.md"), [0xff_u8]).unwrap();

    let report = validate_catalog(root.path());
    assert!(report.findings.iter().any(|finding| {
        finding.check == "default_wiring"
            && finding.path == "tools/validation/ci/runners/run_all_checks.sh"
            && finding.detail == "read-failed"
    }));
    assert!(report.findings.iter().any(|finding| {
        finding.check == "catalog_docs"
            && finding.path == "tools/README.md"
            && finding.detail == "read-failed"
    }));
}

#[test]
fn catalog_cli_adapter_preserves_existing_output_contract() {
    let root = valid_tool_catalog_root();

    let text = run_native_cli(root.path(), &[]);
    assert_eq!(text.status.code(), Some(1));
    assert!(String::from_utf8(text.stdout).unwrap().contains("TOOL_CATALOG=fail"));

    let json_output = run_native_cli(root.path(), &["--format=json"]);
    assert_eq!(json_output.status.code(), Some(1));
    let json = String::from_utf8(json_output.stdout).unwrap();
    assert!(json.contains("agent_canon.catalog_bundle.v1"));
    assert!(json.contains("public-surface.v1"));

    let invalid = run_native_cli(root.path(), &["--format", "yaml"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(String::from_utf8(invalid.stderr).unwrap().contains("invalid choice: 'yaml'"));
}

#[test]
fn public_tool_declarations_are_bidirectionally_complete_native() {
    let root = valid_tool_catalog_root();
    let catalog_path = root.path().join("tools/catalog.yaml");
    let catalog_text = fs::read_to_string(&catalog_path)
        .unwrap()
        .replace("    public: false\n", "    public: true\n");
    root.write("tools/catalog.yaml", &catalog_text);
    let docs_path = root.path().join("documents/tools/tool-docs.toml");
    let public_docs = fs::read_to_string(&docs_path)
        .unwrap()
        .replace("classification = \"internal\"", "classification = \"public\"");
    root.write("documents/tools/tool-docs.toml", &public_docs);
    let catalog = YamlLoader::load_from_str(&catalog_text).unwrap().remove(0);
    let entries = catalog["entries"].as_vec().unwrap();
    let entry_refs = entries.iter().collect::<Vec<_>>();
    assert!(check_tool_docs_manifest(root.path(), &entry_refs).is_empty());

    let catalog_without_public_mark = catalog_text.replace("    public: true\n", "");
    root.write("tools/catalog.yaml", &catalog_without_public_mark);
    let unmarked_catalog =
        YamlLoader::load_from_str(&catalog_without_public_mark).unwrap().remove(0);
    let unmarked_entries = unmarked_catalog["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    let missing_mark = check_tool_docs_manifest(root.path(), &unmarked_entries);
    assert!(missing_mark.iter().any(|finding| {
        finding.render()
            == "TOOL_CATALOG_FINDING=public_tools:documents/tools/tool-docs.toml:missing-public-mark:demo-tool:tools/demo-tool.py"
    }));

    root.write("tools/runtime/manifest/catalog_only.py", "# catalog-only fixture\n");
    root.write("documents/tools/catalog_only.md", "# catalog-only doc\n");
    let with_catalog_only = format!(
        "{catalog_without_public_mark}  - id: catalog-only\n    path: tools/runtime/manifest/catalog_only.py\n    summary: Catalog-only fixture.\n    family: core\n    role: checker\n    status: canonical\n    public: true\n    docs: [documents/tools/catalog_only.md]\n    tests: [tests/demo_tool_test.py]\n    default_wiring: {{ci: false, pr_check: false}}\n"
    );
    let expanded = YamlLoader::load_from_str(&with_catalog_only).unwrap().remove(0);
    let expanded_entries = expanded["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    let findings = check_tool_docs_manifest(root.path(), &expanded_entries);
    assert!(findings.iter().any(|finding| {
        finding.render()
            == "TOOL_CATALOG_FINDING=public_tools:tools/catalog.yaml:missing-public-documentation:catalog-only:tools/runtime/manifest/catalog_only.py"
    }));
}

#[test]
fn missing_non_default_public_catalog_entry_is_reported_native() {
    let root = valid_tool_catalog_root();
    root.write("tools/runtime/manifest/extra.py", "# extra fixture\n");
    root.write("documents/tools/extra.md", "# extra doc\n");
    let docs_path = root.path().join("documents/tools/tool-docs.toml");
    let docs = fs::read_to_string(&docs_path).unwrap()
        + "\n[[tool]]\nid = \"extra-public\"\nclassification = \"public\"\ntool = \"tools/runtime/manifest/extra.py\"\ndoc = \"documents/tools/extra.md\"\n";
    root.write("documents/tools/tool-docs.toml", &docs);
    let catalog_text = fs::read_to_string(root.path().join("tools/catalog.yaml")).unwrap();
    let catalog = YamlLoader::load_from_str(&catalog_text).unwrap().remove(0);
    let entries = catalog["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    let findings = check_tool_docs_manifest(root.path(), &entries);
    assert!(findings.iter().any(|finding| {
        finding.render()
            == "TOOL_CATALOG_FINDING=public_tools:documents/tools/tool-docs.toml:missing-catalog-entry:extra-public:tools/runtime/manifest/extra.py"
    }));
}

#[test]
fn internal_tool_declaration_is_excluded_from_public_set_native() {
    let root = valid_tool_catalog_root();
    let catalog_path = root.path().join("tools/catalog.yaml");
    let catalog_text = fs::read_to_string(catalog_path).unwrap().replace("    public: false\n", "");
    let catalog = YamlLoader::load_from_str(&catalog_text).unwrap().remove(0);
    let entries = catalog["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    let findings = check_tool_docs_manifest(root.path(), &entries);
    assert!(!findings.iter().any(|finding| finding.check == "public_tools"));
}

#[test]
fn distinct_native_selectors_share_one_documented_implementation() {
    let root = TempRoot(tempfile::tempdir().unwrap());
    let tool_path = "tools/native/example.rs";
    let python_doc = "documents/python/example.md";
    let cpp_doc = "documents/cpp/example.md";
    root.write(tool_path, "// shared Rust owner\n");
    root.write(python_doc, "# Python rule inventory\n");
    root.write(cpp_doc, "# C++ rule inventory\n");
    root.write(
        "documents/tools/tool-docs.toml",
        r#"catalog_kind = "agent_canon_tool_docs"
classification_values = ["public", "internal", "compat", "retired", "example"]

tool = [
    { id = "example-first", classification = "public", tool = "tools/native/example.rs", doc = "documents/python/example.md" },
    { id = "example-second", classification = "public", tool = "tools/native/example.rs", doc = "documents/cpp/example.md" },
]
"#,
    );

    let distinct_catalog = YamlLoader::load_from_str(
        "entries:\n  - id: example-first\n    path: tools/native/example.rs\n    public: true\n    docs: [documents/python/example.md]\n    dispatch: {argv: [tools/bin/agent-canon, example-first]}\n  - id: example-second\n    path: tools/native/example.rs\n    public: true\n    docs: [documents/cpp/example.md]\n    dispatch: {argv: [tools/bin/agent-canon, example-second]}\n",
    )
    .unwrap()
    .remove(0);
    let distinct_entries = distinct_catalog["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    assert!(check_tool_docs_manifest(root.path(), &distinct_entries).is_empty());

    let repeated_catalog = YamlLoader::load_from_str(
        "entries:\n  - id: example-first\n    path: tools/native/example.rs\n    public: true\n    docs: [documents/python/example.md]\n    dispatch: {argv: [tools/bin/agent-canon, example-first]}\n  - id: example-second\n    path: tools/native/example.rs\n    public: true\n    docs: [documents/cpp/example.md]\n    dispatch: {argv: [tools/bin/agent-canon, example-first]}\n",
    )
    .unwrap()
    .remove(0);
    let repeated_entries = repeated_catalog["entries"].as_vec().unwrap().iter().collect::<Vec<_>>();
    let findings = check_tool_docs_manifest(root.path(), &repeated_entries);
    assert!(findings
        .iter()
        .any(|finding| finding.check == "tool_docs" && finding.detail == "duplicate-tool"));
}

#[test]
fn route_treats_the_supplied_command_as_data() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(4).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let route = |area: &str, coordination: &[&str]| {
        let context = serde_json::json!({
            "roots":1, "owners":1, "writers":1, "scope_resolved":true, "contract_resolved":true,
            "validation":"touch unexpected", "coordination":coordination,
        });
        use std::process::Stdio;
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agent-canon"));
        cmd.current_dir(temp.path()).args(["route", "--root"]).arg(source).args([
            "--area",
            area,
            "--format",
            "json",
            "--execution-context",
        ]);
        if area != "closeout" {
            return cmd.arg(context.to_string()).output().unwrap();
        }
        let mut child = cmd.arg("-").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        serde_json::to_writer(child.stdin.take().unwrap(), &context).unwrap();
        child.wait_with_output().unwrap()
    };
    for (items, expected) in [(&[][..], "bounded_fast_path"), (&["dependency"][..], "coordination")]
    {
        let result = route("closeout", items);
        assert!(result.status.success(), "{result:?}");
        let data: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(data["execution_route"], expected);
    }
    assert_eq!(route("checks", &[]).status.code(), Some(2));
    assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 0);
}
