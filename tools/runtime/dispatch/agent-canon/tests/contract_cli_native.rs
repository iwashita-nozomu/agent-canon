// @dependency-start
// contract test
// responsibility Exercises run-log contracts through the native CLI.
// upstream implementation ../src/run_log_contract.rs owns the run-log checker
// @dependency-end

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(root: &Path, command: &[&str], args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(command)
        .arg("--root")
        .arg(root)
        .args(args)
        .env_remove("AGENT_CANON_SOURCE_ROOT")
        .output()
        .unwrap()
}

fn put(root: &Path, name: &str, body: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn run_log_reports_only_contract_violations() {
    let root = tempfile::tempdir().unwrap();
    let submit = |method, extras| {
        format!(
            "from jax_util.base import RunLog\nRunLog(solver='s').{method}(context, {extras})\n"
        )
    };
    for (name, source, expected) in [
        ("solver.py", submit("submit_info", "info, source_file='solver.py', func='solve'"), vec![]),
        ("solver.py", submit("submit_info", "info, source_file='solver.py', func='solve', field_names=('res_norm',)"), vec!["manual-info-field-list"]),
        ("solver.py", submit("submit_device", "source_file='solver.py', func='solve', event='iter', residual_norm=1.0"), vec!["iteration-log-without-info"]),
        ("solver.py", submit("submit_info", "info, source_file='solver.py', func='solve', event='iter'"), vec![]),
        ("solver.py", "from jax_util.base import write_info_run_log_event\nwrite_info_run_log_event(context, info, field_names=('x',), source_file='solver.py', func='solve')\n".into(), vec!["direct-run-log-writer-call", "direct-run-log-writer-import"]),
        ("solver.py", "_KKT_INFO_FIELD_NAMES = {'res_norm': 'res_norm'}\n".into(), vec!["summary-field-list-constant"]),
        ("python/jax_util/base/_run_log.py", "def _write_info_run_log_event():\n    pass\ndef _begin_run_log():\n    pass\n".into(), vec![]),
    ] {
        put(root.path(), name, &source);
        let source_path = root.path().join(name);
        let target = if name.starts_with("python/") { "python" } else { source_path.to_str().unwrap() };
        let output = run(root.path(), &["check-run-log-contract"], &["--format", "json", target]);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        let mut codes: Vec<_> = report["findings"].as_array().unwrap().iter()
            .map(|x| x["code"].as_str().unwrap()).collect();
        codes.sort_unstable();
        assert_eq!(codes, expected, "{source}");
        assert_eq!(report["summary"]["findings"].as_u64(), Some(codes.len() as u64));
    }
}
