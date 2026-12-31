// @dependency-start
// contract test
// responsibility Exercises repository layout and source independence through the native CLI.
// upstream implementation ../src/docs/source_independence.rs index policy validation
// @dependency-end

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
    let result = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("run Git on fixture");
    assert!(
        result.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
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
    write(root, "structure.toml", r#"
catalog_kind = "agent_canon_repo_structure_contract"
version = 1
[[profile]]
id = "example"
required = [{ path = "entry", kind = "file" }]
optional = [{ path = "notes", kind = "dir" }]
"#);
    let check = || cli(root, &["repo-structure-contract", "--contract", "structure.toml", "--format", "json"]);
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
    write(
        root,
        "README.md",
        "The tool is distributed outside the product.\n",
    );
    write(
        root,
        ".github/workflows/check.yml",
        "name: ordinary consumer\n",
    );
    write(
        root,
        ".github/workflows/approved.yml",
        "name: references vendor/agent-canon\n",
    );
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
    let args = [
        "docs",
        "check-bootstrap",
        "--root",
        ".",
        "--source-policy",
        "consumer.toml",
    ];
    let initial = cli(root, &args);
    assert!(initial.status.success(), "{initial:?}");

    write(
        root,
        ".gitmodules",
        "[submodule \"source\"]\n path = vendor/agent-canon\n url = ../agent-canon.git\n",
    );
    write(
        root,
        ".github/workflows/check.yml",
        "name: uses checkout_agent_canon_submodule\n",
    );
    write(root, "nested/agent-canon-static-seed.json", "{}");
    write(root, ".agent-canon/data", "staged source\n");
    write(root, "pointer", "../agent-canon\n");
    git(
        root,
        &[
            "add",
            "-f",
            ".gitmodules",
            ".github/workflows/check.yml",
            "nested",
            ".agent-canon",
        ],
    );
    let blob = String::from_utf8(git(root, &["hash-object", "-w", "pointer"])).unwrap();
    let link = format!("120000,{},source-link", blob.trim());
    git(root, &["update-index", "--add", "--cacheinfo", &link]);
    let head = String::from_utf8(git(root, &["rev-parse", "HEAD"])).unwrap();
    let gitlink = format!("160000,{},vendor/agent-canon", head.trim());
    git(root, &["update-index", "--add", "--cacheinfo", &gitlink]);
    let before = git(root, &["ls-files", "--stage", "-z"]);
    // Verify the staged input rather than accidentally reading the working copy.
    write(
        root,
        ".github/workflows/check.yml",
        "name: working copy has no forbidden reference\n",
    );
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
