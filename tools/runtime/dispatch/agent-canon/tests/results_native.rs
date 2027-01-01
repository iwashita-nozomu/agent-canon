// @dependency-start
// contract test
// responsibility Tests publication and selection of the latest result for each variant.
// upstream implementation ../src/latest_result.rs owns the pointer pair and update lock
// @dependency-end

use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn run(root: &Path, name: &str, variant: &str, time: &str) -> PathBuf {
    let path = root.join(name);
    fs::create_dir_all(path.join("summary")).unwrap();
    let manifest = json!({
        "identity": {"schema": "agentcanon.experiment-run-identity/v2",
            "topic": "demo.topic", "variant": variant, "run_name": name},
        "created_at_utc": time
    });
    fs::write(path.join("run_manifest.json"), manifest.to_string()).unwrap();
    fs::write(path.join("summary/summary.json"), "{}").unwrap();
    fs::write(path.join("summary/report.html"), "<html></html>").unwrap();
    path
}

fn latest(root: &Path, variant: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_agent-canon"));
    command.arg("update-latest-result").arg(root).arg("--variant").arg(variant);
    command
}

#[test]
fn racing_updates_keep_the_newest_run_and_leave_other_variants_alone() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap().join("experiments/demo.topic/result");
    let a = run(&root, "run.a", "smoke.v1", "2026-01-01T00:00:00Z");
    let b = run(&root, "run.b", "smoke.v1", "2026-01-02T00:00:00Z");
    let formal = run(&root, "run.c", "formal", "2026-01-03T00:00:00Z");
    let update = |dir| latest(&root, "smoke.v1").arg("--result-dir").arg(dir).output().unwrap();
    assert!(!update(&formal).status.success());
    assert!(latest(&root, "formal").output().unwrap().status.success());
    let first = fs::read(root.join("LATEST.formal.json")).unwrap();
    let picked = latest(&root, "smoke.v1").arg("--select-only").output().unwrap();
    assert!(String::from_utf8_lossy(&picked.stdout).trim_end().ends_with(b.to_str().unwrap()));
    assert!(!root.join("LATEST.smoke.v1.json").exists());

    std::thread::scope(|scope| {
        let earlier = scope.spawn(|| update(&a));
        let later = update(&b);
        for result in [earlier.join().unwrap(), later] {
            assert!(result.status.success(), "{result:?}");
        }
    });
    let current: Value =
        serde_json::from_slice(&fs::read(root.join("LATEST.smoke.v1.json")).unwrap()).unwrap();
    assert_eq!(current["schema"], "agentcanon.experiment-latest/v2");
    assert_eq!(current["identity"]["variant"], "smoke.v1");
    assert_eq!(current["latest_result"], "experiments/demo.topic/result/run.b");
    assert!(current["summary_json"].as_str().unwrap().ends_with("/summary/summary.json"));
    assert!(current["visual_report_html"].as_str().unwrap().ends_with("/summary/report.html"));
    assert!(fs::read_to_string(root.join("LATEST.smoke.v1.md"))
        .unwrap()
        .contains("experiments/demo.topic/result/run.b"));
    assert_eq!(fs::read(root.join("LATEST.formal.json")).unwrap(), first);
    assert!(!root.join("LATEST.json").exists() && !root.join("LATEST.md").exists());
}

#[test]
fn selection_requires_variant_metadata_utc_and_regular_paths() {
    let temp = tempfile::tempdir().unwrap();
    let topic = temp.path().canonicalize().unwrap().join("experiments/demo.topic");
    let root = topic.join("result");
    let select = || latest(&root, "smoke").arg("--select-only").output().unwrap().status.success();
    let dir = run(&root, "a", "smoke", "2026-01-01T00:00:00Z");
    assert!(select());
    fs::write(dir.join("run_manifest.json"), r#"{"topic":"demo.topic","run_name":"a"}"#).unwrap();
    assert!(!select());
    run(&root, "a", "smoke", "2026-01-01T00:00:00Z");
    for invalid in ["2026-01-02T00:00:00", "2026-01-02T00:00:00+09:00"] {
        run(&root, "b", "smoke", invalid);
        assert!(!select());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let dir = run(&root, "b", "smoke", "2026-01-02T00:00:00Z");
        assert!(select());
        let original = dir.join("run_manifest.json");
        let target = dir.join("stored.json");
        fs::rename(&original, &target).unwrap();
        symlink(&target, &original).unwrap();
        assert!(!select());
        fs::rename(target, original).unwrap();
        assert!(select());
        let other = temp.path().join("moved");
        fs::rename(&topic, &other).unwrap();
        symlink(&other, &topic).unwrap();
        assert!(!select());
        assert!(!other.join("result/LATEST.smoke.json").exists());
    }
}
