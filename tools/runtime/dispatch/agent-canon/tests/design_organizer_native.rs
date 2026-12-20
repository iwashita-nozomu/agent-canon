// @dependency-start
// contract test
// responsibility Checks explicit mutation authority and external report ownership.
// upstream implementation ../src/docs.rs owns native organizer planning, reporting, and CLI routing
// upstream implementation ../src/source_mutation.rs owns capability-bound organizer copies
// upstream implementation ../src/runtime_boundary.rs owns external report admission
// @dependency-end

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
#[test]
fn design_tools_require_external_output_and_explicit_mutation_authority() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().canonicalize().unwrap().join("source");
    let runtime = temp.path().canonicalize().unwrap().join("runtime");
    let design = source.join("documents/design");
    fs::create_dir_all(&design).unwrap();
    for file in ["a.md", "b.md"] {
        fs::write(design.join(file), "# Shared\n`foo/bar.py`\n").unwrap();
    }
    let before = content_snapshot(&source);
    let invoke = |tool: &str, args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_agent-canon"))
            .args(["docs", tool])
            .args(args)
            .current_dir(&source)
            .env_remove("AGENT_CANON_RUNTIME_ROOT")
            .env_remove("AGENT_CANON_SOURCE_ROOT")
            .output()
            .unwrap()
    };
    let runtime_args = ["--runtime-root", runtime.to_str().unwrap()];
    for tool in [
        "find-redundant-designs",
        "find-similar-designs",
        "organize-designs",
    ] {
        let denied = invoke(tool, &[]);
        let stderr = String::from_utf8_lossy(&denied.stderr);
        assert_eq!(denied.status.code(), Some(2), "{tool}: {stderr}");
        assert!(
            stderr.contains("explicit runtime root required"),
            "{tool}: {stderr}"
        );
        assert_eq!(content_snapshot(&source), before, "{tool}");

        let allowed = invoke(tool, &runtime_args);
        assert!(
            allowed.status.success(),
            "{tool}: {}",
            String::from_utf8_lossy(&allowed.stderr)
        );
        assert!(
            String::from_utf8_lossy(&allowed.stdout).contains(runtime_args[1]),
            "{tool}"
        );
        assert_eq!(content_snapshot(&source), before, "{tool}");
    }

    let denied = invoke(
        "organize-designs",
        &[runtime_args[0], runtime_args[1], "--apply"],
    );
    assert_eq!(denied.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&denied.stderr).contains("mutation capability"));
    assert_eq!(content_snapshot(&source), before);
}

fn content_snapshot(root: &Path) -> BTreeMap<PathBuf, String> {
    let mut entries = BTreeMap::new();
    collect_content_snapshot(root, root, &mut entries);
    entries
}

fn collect_content_snapshot(root: &Path, current: &Path, entries: &mut BTreeMap<PathBuf, String>) {
    for entry in fs::read_dir(current).expect("source tree remains readable") {
        let entry = entry.expect("source entry remains readable");
        let path = entry.path();
        let relative = path
            .strip_prefix(root)
            .expect("source entry is beneath root")
            .to_path_buf();
        let kind = entry.file_type().expect("source type remains readable");
        if kind.is_dir() {
            entries.insert(relative, "directory".to_string());
            collect_content_snapshot(root, &path, entries);
        } else if kind.is_symlink() {
            entries.insert(
                relative,
                format!(
                    "symlink:{}",
                    fs::read_link(&path).expect("link text exists").display()
                ),
            );
        } else if kind.is_file() {
            let bytes = fs::read(&path).expect("source bytes remain readable");
            entries.insert(relative, format!("file:{}", STANDARD.encode(bytes)));
        } else {
            entries.insert(relative, "other".to_string());
        }
    }
}
