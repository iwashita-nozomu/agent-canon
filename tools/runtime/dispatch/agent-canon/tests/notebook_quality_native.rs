// @dependency-start
// contract test
// responsibility Preserves notebook-quality CLI inputs, findings, metrics, warnings, and Git discovery.
// upstream implementation ../src/notebook_quality.rs notebook checker
// @dependency-end

use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn markdown(source: &str) -> Value {
    json!({"cell_type": "markdown", "metadata": {}, "source": source})
}

fn code(source: &str) -> Value {
    json!({"cell_type": "code", "execution_count": 1, "metadata": {}, "outputs": [], "source": source})
}

fn write_notebook(root: &Path, cells: Vec<Value>) {
    fs::create_dir_all(root.join("jupyter")).unwrap();
    let notebook = json!({
        "cells": cells,
        "metadata": {"kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"}},
        "nbformat": 4,
        "nbformat_minor": 5
    });
    fs::write(root.join("jupyter/demo.ipynb"), notebook.to_string()).unwrap();
}

fn check(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["notebook-quality", "--root"])
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn demo_notebook_passes() {
    let work = tempfile::tempdir().unwrap();
    write_notebook(work.path(), vec![
        markdown("# Demo\n\nThis notebook explains the workflow, keeps tests in tests/, and shows a compact visualization-oriented example for users."),
        code("import matplotlib.pyplot as plt\nplt.plot([0, 1], [0, 1])\nplt.show()"),
    ]);
    let output = check(work.path(), &["jupyter/demo.ipynb"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("NOTEBOOK_QUALITY=pass"));
}

#[test]
fn fine_grained_test_notebook_fails() {
    let work = tempfile::tempdir().unwrap();
    write_notebook(work.path(), vec![
        markdown("# Testy notebook\n\nThis has narrative text, but it still embeds detailed tests that should live under tests/ instead."),
        code("import pytest\nassert 1 + 1 == 2\nplt.plot([0, 1], [0, 1])"),
    ]);
    let output = check(work.path(), &["jupyter/demo.ipynb"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("fine-grained-assertion"));
    assert!(text.contains("pytest-in-notebook"));
}

#[test]
fn missing_visualization_fails() {
    let work = tempfile::tempdir().unwrap();
    write_notebook(work.path(), vec![
        markdown("# Demo without plot\n\nThis notebook has readable explanation, but no code that demonstrates a visual output for the user."),
        code("values = [0, 1, 2]\nvalues"),
    ]);
    let output = check(work.path(), &["jupyter/demo.ipynb"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("missing-visualization"));
}

#[test]
fn error_output_warns() {
    let work = tempfile::tempdir().unwrap();
    let mut cell = code("import matplotlib.pyplot as plt\nplt.plot([0], [0])\nplt.show()");
    cell["outputs"] = json!([{"output_type": "error", "ename": "RuntimeError", "evalue": "boom", "traceback": []}]);
    write_notebook(work.path(), vec![
        markdown("# Demo with error\n\nThis notebook has enough explanation and a plot call, but the stored output records a failed execution."),
        cell,
    ]);
    let output = check(work.path(), &["jupyter/demo.ipynb"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "NOTEBOOK_QUALITY_WARNING=",
        "error-output",
        "NOTEBOOK_QUALITY=pass",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn json_output_preserves_metrics_and_codepoint_counts() {
    let work = tempfile::tempdir().unwrap();
    let narrative = format!("# Demo\n\n{}", "あ😀".repeat(60));
    write_notebook(
        work.path(),
        vec![
            markdown(&narrative),
            code("import matplotlib.pyplot as plt\nplt.plot([0], [1])"),
        ],
    );
    let output = check(work.path(), &["--format", "json", "jupyter/demo.ipynb"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report.as_object().unwrap().len(), 4);
    assert_eq!(report["status"], "pass");
    assert!(report["findings"].is_array());
    assert!(report["warnings"].is_array());
    assert_eq!(
        report["metrics"],
        json!([{
            "path": Path::new("jupyter").join("demo.ipynb"), "markdown_cells": 1, "code_cells": 1,
            "visualization_cells": 1, "error_outputs": 0, "markdown_chars": 128
        }])
    );
}

#[test]
fn arbitrary_thresholds_preserve_integer_values() {
    let work = tempfile::tempdir().unwrap();
    let narrative = "# Demo\n\nshort narrative";
    write_notebook(
        work.path(),
        vec![markdown(narrative), code(&["value = 1"; 81].join("\n"))],
    );
    let positive = "9".repeat(100);
    let negative = format!("-{}", "٩".repeat(100));
    for (threshold, oversized) in [(positive.as_str(), false), (negative.as_str(), true)] {
        let output = check(
            work.path(),
            &[
                "--format",
                "json",
                "--max-code-cell-lines",
                threshold,
                "--min-markdown-chars",
                threshold,
                "jupyter/demo.ipynb",
            ],
        );
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        let findings = report["findings"].as_array().unwrap();
        let large = findings
            .iter()
            .find(|item| item["check"] == "oversized-code-cell");
        let thin = findings
            .iter()
            .find(|item| item["check"] == "thin-narrative");
        assert_eq!(large.is_some(), oversized);
        assert_eq!(thin.is_some(), !oversized);
        if let Some(finding) = large {
            assert_eq!(finding["line"].to_string(), format!("-{}8", "9".repeat(99)));
            assert_eq!(finding["detail"], format!("81 lines exceeds -{positive}"));
        }
        if let Some(finding) = thin {
            assert_eq!(
                finding["detail"],
                format!("23 Markdown chars is below {positive}")
            );
        }
    }
}

#[test]
fn unicode_integer_threshold_uses_decimal_digits() {
    let work = tempfile::tempdir().unwrap();
    write_notebook(
        work.path(),
        vec![
            markdown(&format!("#{}", "a".repeat(119))),
            code("import matplotlib.pyplot as plt\nplt.plot([0], [1])"),
        ],
    );
    let output = check(
        work.path(),
        &[
            "--format",
            "json",
            "--min-markdown-chars",
            "١٢١",
            "jupyter/demo.ipynb",
        ],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let thin = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["check"] == "thin-narrative")
        .unwrap();
    assert_eq!(thin["detail"], "120 Markdown chars is below 121");
}

#[test]
fn changed_mode_discovers_modified_notebook() {
    let work = tempfile::tempdir().unwrap();
    let root = work.path();
    write_notebook(
        root,
        vec![
            markdown("# Demo\n\nReadable notebook narrative with visualization."),
            code("import matplotlib.pyplot as plt\nplt.plot([0], [0])"),
        ],
    );
    for args in [
        vec!["init"],
        vec!["config", "user.email", "test@example.invalid"],
        vec!["config", "user.name", "Test User"],
        vec!["add", "."],
        vec!["commit", "-m", "initial"],
    ] {
        let output = Command::new("git")
            .current_dir(root)
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    write_notebook(
        root,
        vec![
            markdown("# Demo\n\nReadable notebook narrative with visualization."),
            code("assert True\nplt.plot([0], [0])"),
        ],
    );
    let output = check(root, &["--changed"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("fine-grained-assertion"));
}
