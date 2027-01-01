// @dependency-start
// contract test
// responsibility Exercises dependency selection, graph scope and external report destinations.
// upstream implementation ../../src/dependency_headers.rs selects files and validates declarations
// upstream implementation ../../src/source_dependency_graph.rs projects tracked relations
// @dependency-end

use super::{cli, git, write};
use std::{fs, path::Path, process::Output};

fn commit(root: &Path) {
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(
        root,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "fixture",
        ],
    );
}

fn manifest(edges: &str) -> String {
    format!("# @dependency-start\n# contract test\n# responsibility Test file.\n{edges}# @dependency-end\n")
}

fn report(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn headers_follow_declared_and_requested_surfaces() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let registry = "documents/design/dependency-contract-kinds.toml";
    let run = |args: &[&str]| cli(root, &[&["check-dependency-headers"][..], args].concat());
    commit(root);
    write(root, "scoped.sh", &manifest(""));
    assert!(run(&["--changed", "--surface", "scoped.sh"]).status.success());
    assert!(!root.join(registry).exists());

    let schema = "schema = 'agent_canon.dependency_contract_kinds.v1'\nallowed_kinds = ['test']\n";
    for value in ["[", "[]", "['scoped.sh']"] {
        write(root, registry, &format!("{schema}header_surfaces = {value}\n"));
        let output = run(&["--changed"]);
        assert_eq!(output.status.success(), value == "['scoped.sh']", "{}", report(&output));
    }
    write(root, "extra.sh", "echo extra\n");
    assert!(run(&[]).status.success());
    assert!(!run(&["--changed", "--surface", "extra.sh"]).status.success());
    write(root, "scoped.sh", "echo scoped\n");
    assert!(report(&run(&[])).contains("scoped.sh"));
}

#[test]
fn headers_skip_non_sources_and_distinguish_invalid_edges() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let doc = "---\nname: example\n---\n<!--\n@dependency-start\ncontract skill\nresponsibility Example.\n@dependency-end\n-->\n";
    write(root, "SKILL.md", doc);
    write(root, "binary.md", "a\0b");
    write(root, "__init__.py", "\"\"\"Repository-local package namespace.\"\"\"\n");
    #[cfg(unix)]
    {
        write(root, "unmarked.md", "plain text");
        std::os::unix::fs::symlink("unmarked.md", root.join("link.md")).unwrap();
    }
    let run = || {
        cli(root, &["check-dependency-headers", "SKILL.md", "binary.md", "__init__.py", "link.md"])
    };
    let result = run();
    assert!(result.status.success(), "{}", report(&result));
    write(root, "SKILL.md", &doc.replace("contract skill", "contract unknown"));
    assert!(!run().status.success());

    write(
        root,
        "input.sh",
        &manifest("# downstream test source.sh bad kind\n# upstream design ../out.md escape\n"),
    );
    let output = cli(root, &["check-dependency-headers", "input.sh"]);
    assert!(!output.status.success());
    for code in ["manifest-grammar", "target-escapes-root"] {
        assert!(report(&output).contains(code), "{}", report(&output));
    }
}

#[cfg(unix)]
mod scripts {
    use super::*;
    use std::process::Command;

    const SCAN: &str = "analysis/dependencies/scan_dependency_headers.sh";
    const FORMAT: &str = "validation/semantic/dependencies/check_dependency_header_format.sh";
    const GRAPH: &str = "analysis/dependencies/check_dependency_graph.sh";
    const REVIEW: &str = "analysis/dependencies/run_repo_dependency_review.sh";

    fn command(root: &Path, script: &str) -> Command {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut command = Command::new("bash");
        let control = root.parent().unwrap();
        command
            .current_dir(root)
            .arg(tools.join(script))
            .env("AGENT_CANON_NATIVE_BIN", env!("CARGO_BIN_EXE_agent-canon"))
            .env("AGENT_CANON_CLI", env!("CARGO_BIN_EXE_agent-canon"))
            .env("AGENT_CANON_CONTROL_PARENT_ROOT", control)
            .env("AGENT_CANON_RUNTIME_ROOT", control.join("runtime"));
        command
    }

    #[test]
    fn explicit_coverage_and_path_safety() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("repo");
        write(&root, "README.md", "# Context\n");
        let run = |name, args: &[&str]| command(&root, name).args(args).output().unwrap();
        let output = run(SCAN, &["README.md"]);
        assert!(output.status.success());
        assert!(report(&output).contains("MISSING_DEPENDENCY_MANIFEST=README.md"));
        assert_eq!(run(SCAN, &["--fail-missing", "README.md"]).status.code(), Some(1));
        for file in ["script.sh", "config.toml"] {
            write(&root, file, &manifest("# upstream design README.md context\n"));
        }
        assert!(run(SCAN, &["--fail-missing", "script.sh", "config.toml"]).status.success());
        assert!(run(FORMAT, &["--require-header", "script.sh", "config.toml"]).status.success());
        write(&root, "script.sh", &manifest("# upstream design ../escape.md context\n"));
        assert!(!run(FORMAT, &["script.sh"]).status.success());
    }

    #[test]
    fn cycle_selection_uses_unchanged_nodes_and_excludes_references() {
        let work = tempfile::tempdir().unwrap();
        let root = work.path().join("repo");
        let run = |args: &[&str]| command(&root, GRAPH).args(args).output().unwrap();
        let a = manifest("# downstream implementation b.sh consumer\n");
        write(&root, "a.sh", &a);
        write(&root, "b.sh", &manifest(""));
        write(
            &root,
            "c.sh",
            &manifest(
                "# upstream implementation b.sh owner\n# downstream implementation a.sh consumer\n",
            ),
        );
        commit(&root);
        let empty = run(&["--changed", "--print-edges"]);
        assert!(empty.status.success() && !report(&empty).contains('\t'));
        for args in [&[][..], &["--changed", "a.sh"]] {
            let result = run(args);
            assert!(!result.status.success());
            let text = report(&result);
            let cycle =
                text.lines().find(|line| line.starts_with("dependency cycle includes ")).unwrap();
            assert!(["a.sh", "b.sh", "c.sh"].iter().all(|name| cycle.contains(name)));
        }
        write(&root, "a.sh", &format!("{a}# touched\n"));
        assert!(!run(&["--changed"]).status.success());
        write(&root, "a.sh", &manifest("# downstream reference b.sh note\n"));
        let refs = run(&["--print-edges"]);
        assert!(
            refs.status.success() && report(&refs).contains("downstream\treference\ta.sh\tb.sh")
        );
        write(&root, "a.sh", &manifest("# upstream implementation a.sh self\n"));
        let result = run(&["--cycle-report-only"]);
        assert!(!result.status.success() && report(&result).contains("self reference"));
    }

    #[test]
    fn review_uses_external_runtime_and_preserves_the_source() {
        let work = tempfile::tempdir().unwrap();
        let parent = work.path().join("caller");
        let root = work.path().join("source");
        fs::create_dir(&parent).unwrap();
        fs::create_dir(&root).unwrap();
        commit(&parent);
        let runtime = work.path().join("runtime");
        let output = runtime.join("reports/dependency.tsv");
        let graph = |dest: &Path| {
            command(&parent, GRAPH)
                .arg("--root")
                .arg(&root)
                .arg("--graph-tsv")
                .arg(dest)
                .output()
                .unwrap()
        };
        assert!(graph(&output).status.success());
        assert_eq!(fs::read_to_string(output).unwrap(), "direction\tkind\tsource\ttarget\n");
        assert!(!graph(&root.join("outside.tsv")).status.success());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        let scratch = runtime.join("tmp/dependency-graph");
        assert!(!scratch.exists() || fs::read_dir(scratch).unwrap().next().is_none());

        write(&root, "a.sh", &manifest(""));
        write(&root, "b.sh", &manifest("# upstream design a.sh fixture\n"));
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        let missing =
            command(&root, REVIEW).env_remove("AGENT_CANON_RUNTIME_ROOT").output().unwrap();
        assert_eq!(missing.status.code(), Some(2));
        let dir = runtime.join("reports/review");
        let check = command(&root, REVIEW)
            .args(["--fail-missing", "--report-dir"])
            .arg(&dir)
            .output()
            .unwrap();
        assert!(
            check.status.success(),
            "{}\n{}",
            report(&check),
            String::from_utf8_lossy(&check.stderr)
        );
        for file in ["dependency_graph.tsv", "dependency_edit_scope.txt"] {
            assert!(dir.join(file).is_file());
        }
    }
}
