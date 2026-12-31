"""Integration coverage for the dependency review shell entrypoints."""

# @dependency-start
# contract test
# responsibility Verifies scanner, format-wrapper, and repo-review routing behavior.
# upstream design ../../documents/design/dependency-manifest-design.md defines the source manifest format
# upstream implementation ../../tools/analysis/dependencies/scan_dependency_headers.sh reports missing manifests
# upstream implementation ../../tools/validation/semantic/dependencies/check_dependency_header_format.sh validates manifests
# upstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh runs the repository review route
# @dependency-end

from __future__ import annotations

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
SCAN = PROJECT_ROOT / "tools/analysis/dependencies/scan_dependency_headers.sh"
FORMAT = (
    PROJECT_ROOT
    / "tools/validation/semantic/dependencies/check_dependency_header_format.sh"
)
GRAPH = PROJECT_ROOT / "tools/analysis/dependencies/check_dependency_graph.sh"
REPO_REVIEW = PROJECT_ROOT / "tools/analysis/dependencies/run_repo_dependency_review.sh"


def runtime_root_for(root: Path) -> Path:
    """Keep review scratch beside the temporary source fixture."""
    return root.parent / f".{root.name}.agent-canon-runtime"


def tool_environment(root: Path) -> dict[str, str]:
    environment = os.environ.copy()
    environment.update(
        {
            "AGENT_CANON_RUNTIME_ROOT": str(runtime_root_for(root)),
            "AGENT_CANON_CONTROL_PARENT_ROOT": str(root.parent.resolve()),
        }
    )
    return environment


def run_tool(*args: str, root: Path) -> subprocess.CompletedProcess[str]:
    """Run a repository-owned dependency shell entrypoint."""
    return subprocess.run(
        ["bash", *args],
        cwd=PROJECT_ROOT,
        check=False,
        capture_output=True,
        text=True,
        env=tool_environment(root),
    )


def write_manifest(path: Path, *, comment: str = "#") -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(
        "\n".join(
            [
                f"{comment} @dependency-start",
                f"{comment} contract test",
                f"{comment} responsibility Defines a dependency fixture.",
                f"{comment} upstream design README.md repository context",
                f"{comment} @dependency-end",
                "",
            ]
        ),
        encoding="utf-8",
    )


class DependencyManifestToolTest(unittest.TestCase):
    """Exercise the public shell routes without duplicating parser case matrices."""

    def test_scanner_reports_missing_source_and_can_fail_on_request(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir) / "source"
            root.mkdir()
            source = root / "doc.md"
            source.write_text("# Doc\n", encoding="utf-8")

            report = run_tool(str(SCAN), "--root", str(root), str(source), root=root)
            strict = run_tool(
                str(SCAN), "--root", str(root), "--fail-missing", str(source), root=root
            )

            self.assertEqual(report.returncode, 0, report.stdout + report.stderr)
            self.assertIn("MISSING_DEPENDENCY_MANIFEST=doc.md", report.stdout)
            self.assertIn("realpath=doc.md", report.stdout)
            self.assertEqual(strict.returncode, 1, strict.stdout + strict.stderr)
            self.assertIn("DEPENDENCY_HEADER_SCAN=fail", strict.stdout)

    def test_scanner_and_format_wrapper_accept_shell_and_toml_manifests(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir) / "source"
            root.mkdir()
            (root / "README.md").write_text("# Context\n", encoding="utf-8")
            shell = root / "script.sh"
            toml = root / "config.toml"
            write_manifest(shell, comment="#")
            write_manifest(toml, comment="#")

            scan = run_tool(
                str(SCAN),
                "--root",
                str(root),
                "--fail-missing",
                str(shell),
                str(toml),
                root=root,
            )
            formatted = run_tool(
                str(FORMAT),
                "--root",
                str(root),
                "--require-header",
                str(shell),
                str(toml),
                root=root,
            )

            self.assertEqual(scan.returncode, 0, scan.stdout + scan.stderr)
            self.assertEqual(formatted.returncode, 0, formatted.stdout + formatted.stderr)
            self.assertIn("DEPENDENCY_HEADER_SCAN=pass", scan.stdout)
            self.assertIn("DEPENDENCY_HEADER_FORMAT=pass", formatted.stdout)

    def test_format_wrapper_rejects_dependency_paths_outside_root(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir) / "source"
            source = root / "nested" / "doc.md"
            write_manifest(source)
            text = source.read_text(encoding="utf-8").replace(
                "README.md", "../../outside.md"
            )
            source.write_text(text, encoding="utf-8")

            result = run_tool(str(FORMAT), "--root", str(root), str(source), root=root)

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("DEPENDENCY_HEADER_FORMAT=fail", result.stdout)

    def test_repo_review_uses_worktree_and_writes_runtime_report(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir) / "source"
            root.mkdir()
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            readme = root / "README.md"
            readme.write_text(
                "\n".join(
                    [
                        "<!--",
                        "@dependency-start",
                        "contract test",
                        "responsibility Defines the review root.",
                        "@dependency-end",
                        "-->",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            target = root / "target.md"
            target.write_text(
                "\n".join(
                    [
                        "# Target",
                        "<!--",
                        "@dependency-start",
                        "contract test",
                        "responsibility Defines the review target.",
                        "upstream design README.md repository context",
                        "@dependency-end",
                        "-->",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            subprocess.run(
                ["git", "-C", str(root), "add", "README.md", "target.md"],
                check=True,
            )
            report = runtime_root_for(root) / "reports" / "dependency-review"

            result = subprocess.run(
                ["bash", str(REPO_REVIEW), "--fail-missing", "--report-dir", str(report)],
                cwd=root,
                check=False,
                capture_output=True,
                text=True,
                env=tool_environment(root),
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("REPO_DEPENDENCY_REVIEW=pass", result.stdout)
            self.assertTrue((report / "dependency_graph.tsv").is_file())
            self.assertTrue((report / "dependency_edit_scope.txt").is_file())


if __name__ == "__main__":
    unittest.main()
