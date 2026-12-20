// @dependency-start
// contract test
// responsibility Checks containment of design analysis output.
// upstream implementation ../src/docs.rs owns native design similarity CLI and external report admission
// upstream implementation ../src/python_sequence_matcher.rs owns CPython-compatible matching and ratio
// @dependency-end

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct TempRoot(PathBuf);

impl TempRoot {
    fn new() -> Self {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after the epoch")
            .as_nanos();
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "agent-canon-design-similarity-{}-{elapsed:x}-{sequence:x}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temporary test root is created");
        Self(path.canonicalize().expect("temporary root is canonical"))
    }

    fn source(&self) -> PathBuf {
        self.0.join("source")
    }

    fn runtime(&self) -> PathBuf {
        self.0.join("runtime")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn native_similarity_default_report_is_run_scoped_in_external_runtime() {
    let temp = TempRoot::new();
    let source = temp.source();
    let runtime = temp.runtime();
    write(&source.join("documents/design/a.md"), "shared design");
    write(&source.join("documents/design/b.md"), "shared design");

    let output = run_native(&source, &runtime, &["--min", "1"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let report_path = stdout_report_path(&output);
    assert!(report_path.starts_with(runtime.join("tasks/similar-designs")));
    assert_eq!(
        report_path.file_name().and_then(|name| name.to_str()),
        Some("similar_designs_report.txt")
    );
    assert!(report_path.is_file());
    assert!(!source.join("reports").exists());
}

fn run_native(source: &Path, runtime: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_agent-canon"));
    command
        .arg("docs")
        .arg("find-similar-designs")
        .arg("--design-root")
        .arg("documents/design")
        .args(extra)
        .arg("--runtime-root")
        .arg(runtime)
        .current_dir(source)
        .env_remove("AGENT_CANON_RUNTIME_ROOT");
    command.output().expect("native CLI starts")
}

fn stdout_report_path(output: &Output) -> PathBuf {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let path = stdout
        .strip_prefix("Report written to ")
        .expect("successful CLI names its report")
        .trim();
    PathBuf::from(path)
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("fixture file has a parent"))
        .expect("fixture parent is created");
    fs::write(path, text).expect("fixture file is written");
}
