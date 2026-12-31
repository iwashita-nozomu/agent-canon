// @dependency-start
// contract test
// responsibility Exercises repository layout and source independence through the native CLI.
// upstream implementation ../src/docs/source_independence.rs index policy validation
// @dependency-end

#[path = "support/dependency_checks.rs"]
mod dependency_checks;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .current_dir(root)
        .args(args)
        .output()
        .expect("run native consumer check")
}

fn git(root: &Path, args: &[&str]) -> Vec<u8> {
    let result =
        Command::new("git").current_dir(root).args(args).output().expect("run Git on fixture");
    assert!(result.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&result.stderr));
    result.stdout
}

fn write(root: &Path, relative: &str, content: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn required_paths_determine_structure_readiness() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    write(
        root,
        "structure.toml",
        r#"
catalog_kind = "agent_canon_repo_structure_contract"
version = 1
[[profile]]
id = "example"
required = [{ path = "entry", kind = "file" }]
optional = [{ path = "notes", kind = "dir" }]
"#,
    );
    let check = || {
        cli(root, &["repo-structure-contract", "--contract", "structure.toml", "--format", "json"])
    };
    let missing = check();
    assert_eq!(missing.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(report["findings"][0]["path"], "entry");
    write(root, "entry", "ok");
    assert!(check().status.success());
}

#[test]
fn declared_source_policy_checks_index_without_requiring_seed_files() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    git(root, &["init", "-q"]);
    write(root, "README.md", "The tool is distributed outside the product.\n");
    write(root, ".github/workflows/check.yml", "name: ordinary consumer\n");
    write(root, ".github/workflows/approved.yml", "name: references vendor/agent-canon\n");
    write(
        root,
        "consumer.toml",
        r#"
source_name_pattern = '(?i)agent[\W_]*canon'
forbidden_paths = ["vendor/agent-canon", ".agent-canon"]
forbidden_path_fragments = ["agent-canon-static-seed"]
[[references]]
paths = [".github/workflows"]
allow_paths = [".github/workflows/approved.yml"]
forbidden = ["vendor/agent-canon", "checkout_agent_canon_submodule"]
"#,
    );
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "consumer",
        ],
    );
    let args = ["docs", "check-bootstrap", "--root", ".", "--source-policy", "consumer.toml"];
    let initial = cli(root, &args);
    assert!(initial.status.success(), "{initial:?}");

    write(
        root,
        ".gitmodules",
        "[submodule \"source\"]\n path = vendor/agent-canon\n url = ../agent-canon.git\n",
    );
    write(root, ".github/workflows/check.yml", "name: uses checkout_agent_canon_submodule\n");
    write(root, "nested/agent-canon-static-seed.json", "{}");
    write(root, ".agent-canon/data", "staged source\n");
    write(root, "pointer", "../agent-canon\n");
    git(
        root,
        &["add", "-f", ".gitmodules", ".github/workflows/check.yml", "nested", ".agent-canon"],
    );
    let blob = String::from_utf8(git(root, &["hash-object", "-w", "pointer"])).unwrap();
    let link = format!("120000,{},source-link", blob.trim());
    git(root, &["update-index", "--add", "--cacheinfo", &link]);
    let head = String::from_utf8(git(root, &["rev-parse", "HEAD"])).unwrap();
    let gitlink = format!("160000,{},vendor/agent-canon", head.trim());
    git(root, &["update-index", "--add", "--cacheinfo", &gitlink]);
    let before = git(root, &["ls-files", "--stage", "-z"]);
    // Verify the staged input rather than accidentally reading the working copy.
    write(root, ".github/workflows/check.yml", "name: working copy has no forbidden reference\n");
    let output = cli(root, &args);
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{text}");
    for fragment in [
        "forbidden-source-submodule: .gitmodules",
        "forbidden-source-gitlink: vendor/agent-canon",
        "forbidden-source-symlink: source-link",
        "forbidden-source-path: nested/agent-canon-static-seed.json",
        "forbidden-source-path: .agent-canon/data",
        "forbidden-source-reference: .github/workflows/check.yml: checkout_agent_canon_submodule",
    ] {
        assert!(text.contains(fragment), "{text}");
    }
    assert!(!text.contains("approved.yml"), "{text}");
    assert_eq!(before, git(root, &["ls-files", "--stage", "-z"]));
}

const ALLOWLIST: &str = "documents/contracts/static-seed-allowlist.toml";
const CONFIG: &str = ".codex/config.toml";
const ROLE: &str = ".codex/agents/worker.toml";
const SOURCE_PREFIXES: &[&str] = &[
    "AgEnTs/SkIlLs/",
    "AgEnTs/MoDeL_PrOfIlEs.ToMl",
    "ToOlS/AgEnT_ToOlS/",
    "../../AgEnTs/",
    "../../ToOlS/",
];

#[test]
fn static_seed_exports_only_the_committed_roles_and_works_in_isolation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let repo = root.join("source");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let text = fs::read_to_string(source.join(ALLOWLIST)).unwrap();
    let manifest = text.parse::<toml_edit::DocumentMut>().unwrap();
    let paths = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect::<Vec<_>>();
    write(&repo, ALLOWLIST, &text);
    for &path in &paths {
        write(&repo, path, &fs::read_to_string(source.join(path)).unwrap());
    }
    write(&repo, "unlisted.txt", "private");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "roles",
        ],
    );
    let commit = String::from_utf8(git(&repo, &["rev-parse", "HEAD"])).unwrap();
    write(&repo, ROLE, "uncommitted change");

    for output in ["one", "two"] {
        let result = cli(
            root,
            &[
                "template-bundle",
                "export",
                "--source-root",
                "source",
                "--source-ref",
                "HEAD",
                "--profile",
                "static-seed",
                "--output",
                output,
            ],
        );
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    }
    fs::remove_dir_all(repo).unwrap();
    let seed = root.join("one");
    let check =
        || cli(&seed, &["docs", "check-bootstrap", "--root", ".", "--static-seed-consumer"]);
    let result = check();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stdout));
    git(&seed, &["init", "-q"]);
    let listing = String::from_utf8(git(&seed, &["ls-files", "--others"])).unwrap();
    let mut expected = paths;
    expected.push("agent-canon-static-seed.json");
    expected.sort_unstable();
    assert_eq!(listing.lines().collect::<Vec<_>>(), expected);
    for file in expected {
        let path = seed.join(file);
        assert!(path.symlink_metadata().unwrap().is_file());
        assert_eq!(fs::read(path).unwrap(), fs::read(root.join("two").join(file)).unwrap());
    }
    let provenance: serde_json::Value =
        serde_json::from_slice(&fs::read(seed.join("agent-canon-static-seed.json")).unwrap())
            .unwrap();
    assert_eq!(provenance["source_commit"], commit.trim());

    for file in [ROLE, CONFIG] {
        let original = fs::read_to_string(seed.join(file)).unwrap();
        for prefix in SOURCE_PREFIXES {
            write(&seed, file, &format!("example = '{prefix}x'\n{original}"));
            assert_eq!(check().status.code(), Some(1), "{file}: {prefix}");
        }
        write(&seed, file, &format!("# agents/skills/ in a comment\n{original}"));
        assert!(check().status.success());
    }
    write(&seed, "vendor/agent-canon/README.md", "source");
    assert_eq!(check().status.code(), Some(1));
    #[cfg(unix)]
    {
        fs::remove_dir_all(seed.join("vendor")).unwrap();
        fs::remove_file(seed.join(ROLE)).unwrap();
        std::os::unix::fs::symlink(source.join(ROLE), seed.join(ROLE)).unwrap();
        assert_eq!(check().status.code(), Some(1));
    }
}

#[test]
fn role_configuration_round_trips_and_detects_out_of_sync_views() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let profiles = include_str!("../../../../../agents/model_profiles.toml");
    let settings = include_str!("../../../../../.codex/config.toml");
    write(root, "agents/model_profiles.toml", profiles);
    write(root, CONFIG, settings);
    fs::create_dir(root.join(".codex/agents")).unwrap();
    let run = |options: &[&str]| {
        cli(root, &[&["evaluate-codex-agent-roles", "--root", "."][..], options].concat())
    };
    let generate = || run(&["--generate-role-views"]);
    let check = || run(&["--check-role-views"]);
    let generated = generate();
    assert!(generated.status.success(), "{generated:?}");
    assert_eq!(fs::read_to_string(root.join(CONFIG)).unwrap(), settings);
    assert_eq!(fs::read_to_string(root.join("agents/model_profiles.toml")).unwrap(), profiles);
    assert!(check().status.success());
    let result = run(&[]);
    assert!(result.status.success(), "{result:?}");

    let role = ".codex/agents/skill_evaluator.toml";
    let text = fs::read_to_string(root.join(role)).unwrap();
    write(root, role, &format!("{text}\nsandbox_mode = 'read-only'\napproval_policy = 'never'\n"));
    assert!(!check().status.success());
    assert_eq!(run(&[]).status.code(), Some(1));
    fs::remove_file(root.join(role)).unwrap();
    assert_eq!(run(&[]).status.code(), Some(1));
    write(root, CONFIG, &format!("{settings}\n[agents.unknown]\ndescription = 'Extra role'\nconfig_file = 'agents/unknown.toml'\n"));
    assert!(!generate().status.success());
    assert!(!root.join(".codex/agents/unknown.toml").exists());
}

#[test]
fn repository_ownership_uses_the_local_manifest_and_reports_gaps() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let run =
        |args: &[&str]| cli(root, &[&["responsibility-scope", "--root", "."][..], args].concat());
    let query = |path: &str| {
        let result = run(&["--format", "json", "--path", path]);
        assert_eq!(result.status.code(), Some(1));
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        report["path_owners"][0]["scope_ids"].clone()
    };
    let file = "responsibility-scope.toml";
    let manifest = r#"
catalog_kind = "agent_canon_responsibility_scope"
version = 1
owner_values = ["example"]
class_values = ["tooling"]
[[scope]]
id = "source"
owner = "example"
class = "tooling"
description = "Shared files."
paths = ["tools/**", "responsibility-scope.toml"]
protecting_tools = ["tools/check.rs"]
issues = []
"#;
    write(
        root,
        "tools/catalog.yaml",
        "version: 1\nentries:\n  - id: check\n    path: tools/check.rs\n",
    );
    write(root, "tools/check.rs", "// fixture");
    let nested = format!("vendor/agent-canon/{file}");
    write(root, &nested, manifest);
    assert_eq!(run(&[]).status.code(), Some(1));
    fs::rename(root.join(nested), root.join(file)).unwrap();
    let valid = run(&[]);
    assert!(valid.status.success(), "{valid:?}");
    write(root, "README.md", "unowned");
    assert_eq!(query("README.md"), serde_json::json!([]));

    let duplicate = manifest.split_once("[[scope]]").unwrap().1.replace("source", "also");
    write(root, file, &format!("{manifest}[[scope]]{duplicate}"));
    assert_eq!(query("tools/check.rs"), serde_json::json!(["source", "also"]));
    write(root, file, &manifest.replace("check.rs", "missing.rs"));
    let result = run(&[]);
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(
        text.contains("missing:tools/missing.rs") && text.contains("uncataloged:tools/missing.rs")
    );
}

#[test]
fn semantic_checks_require_a_real_witness_inside_the_selected_root() {
    use toml_edit::{value, DocumentMut};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    let template = include_str!(
        "../../../../../templates/documents/semantic-responsibility-contract.template.toml"
    );
    write(&root, "templates/documents/semantic-responsibility-contract.template.toml", template);
    let mut document = template.parse::<DocumentMut>().unwrap();
    let policy = document["policy_ref"].as_str().unwrap();
    write(&root, policy, "# Contract");
    write(&root, "inside/test.md", "evidence");
    write(&root, "outputs/plan", "plan");
    document["policy_ref"] = value(format!("repo:{policy}"));
    document["instance_kind"] = value("task");
    document["active_design_packet_ref"] = value("artifact:plan");
    for key in ["run_id", "task_id", "responsibility_id", "semantic_grouping"] {
        document[key] = value("example");
    }
    let delta = &mut document["semantic_delta"][0];
    delta["id"] = value("change");
    delta["summary"] = value("Update the operation.");
    delta["implementation_action"] = value("extend");
    delta["design_refs"].as_array_mut().unwrap().push("artifact:plan");
    let obligation = &mut delta["obligation"][0];
    obligation["id"] = value("result");
    obligation["claim"] = value("The updated operation is used.");
    obligation["verification_owner_kind"] = value("existing_test");
    obligation["verification_owner"] = value("test");
    obligation["primary_verification_ref"] = value("repo:inside/test.md");
    obligation["contract_ref"] = value("artifact:plan");
    obligation["changed_mechanism_ref"] = value("repo:inside/test.md");
    obligation["observable_assertion"] = value("new result");
    obligation["decidable_oracle"] = value("expected result");
    let check = |data: &DocumentMut| {
        write(&root, "instance.toml", &data.to_string());
        cli(
            &root,
            &[
                "check-semantic-responsibility-contract",
                "--instance",
                "instance.toml",
                "--artifact-root",
                "outputs",
            ],
        )
    };
    let missing = check(&document);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("removal_witness"), "{missing:?}");
    document["semantic_delta"][0]["obligation"][0]["removal_witness"] =
        value("repo:inside/test.md");
    let valid = check(&document);
    assert!(valid.status.success(), "{valid:?}");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        for i in 0..48 {
            let target = if i == 47 { "inside".to_owned() } else { format!("link{}", i + 1) };
            symlink(target, root.join(format!("link{i}"))).unwrap();
        }
        document["semantic_delta"][0]["obligation"][0]["primary_verification_ref"] =
            value("repo:link0/test.md");
        assert!(check(&document).status.success());
        write(dir.path(), "test.md", "outside");
        fs::remove_file(root.join("link47")).unwrap();
        symlink("..", root.join("link47")).unwrap();
        assert_eq!(check(&document).status.code(), Some(1));
    }
}

#[test]
fn bootstrap_checks_only_derived_names_and_rejects_source_links() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let check = || cli(root, &["docs", "check-bootstrap", "--root", "."]).status.code();
    write(root, "README.md", "docker build -t project-template -f docker/Dockerfile .");
    for project in ["", "[tool.other]\nname='other'", "[project]\nname=42", "[project]\nname='  '"]
    {
        write(root, "pyproject.toml", project);
        assert_eq!(check(), Some(0));
    }
    write(root, "pyproject.toml", "[project]\nname='derived'");
    assert_eq!(check(), Some(1));
    write(root, "README.md", "[doc](/mnt/l/workspace/project_template/README.md)");
    assert_eq!(check(), Some(1));
    write(root, "README.md", "docker build -t derived -f docker/Dockerfile .");
    assert_eq!(check(), Some(0));
    let contract = "agents/skills/start-repository.md";
    write(root, contract, "make agent-canon-ensure-latest");
    assert_eq!(check(), Some(1));
    #[cfg(unix)]
    {
        fs::remove_file(root.join(contract)).unwrap();
        std::os::unix::fs::symlink(root.join("README.md"), root.join(contract)).unwrap();
        assert_eq!(check(), Some(1));
    }
}
