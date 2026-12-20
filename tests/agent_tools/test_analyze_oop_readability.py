"""Tests for the OOP readability analyzer."""

# @dependency-start
# contract test
# responsibility Tests OOP readability analyzer behavior.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/oop/readability.rs shared analyzer report fields
# upstream design ../../documents/conventions/object-oriented-design.md OOP boundary policy
# upstream design ../../agents/skills/oop-readability-check.md OOP gate
# @dependency-end

from __future__ import annotations

import json
import os
import shlex
import shutil
import subprocess
import tempfile
import unittest
from collections.abc import Mapping
from pathlib import Path
from types import MappingProxyType

PROJECT_ROOT = Path(__file__).resolve().parents[2]
NATIVE_CLI = (
    os.environ.get("AGENT_CANON_NATIVE_BIN")
    or os.environ.get("AGENT_CANON_CLI")
    or str(PROJECT_ROOT / "tools/bin/agent-canon")
)
EMPTY_ENV: Mapping[str, str] = MappingProxyType({})


class AnalyzeOopReadabilityTest(unittest.TestCase):
    """Verify analyzer typed evidence and finding output."""

    def run_analyzer(
        self,
        root: Path,
        *args: str,
        env: Mapping[str, str] = EMPTY_ENV,
    ) -> subprocess.CompletedProcess[str]:
        """Run the analyzer against a temporary root."""
        return subprocess.run(
            [NATIVE_CLI, "oop-python-readability", "--root", str(root), *args],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
            env={**os.environ, **env},
        )

    def run_cpp_analyzer(
        self, root: Path, *args: str, env: Mapping[str, str] = EMPTY_ENV
    ) -> subprocess.CompletedProcess[str]:
        """Run the C++ analyzer against a temporary root."""
        return subprocess.run(
            [NATIVE_CLI, "oop-cpp-readability", "--root", str(root), *args],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
            env={**os.environ, **env},
        )

    def git(self, root: Path, *args: str) -> None:
        """Run a git command in a temporary analyzer fixture."""
        subprocess.run(["git", *args], cwd=root, check=True, capture_output=True)

    def commit_all(self, root: Path) -> None:
        """Commit the current temporary fixture contents."""
        self.git(root, "add", ".")
        self.git(root, "commit", "-m", "baseline")

    def test_symlink_and_source_paths_do_not_duplicate_findings(self) -> None:
        """Root symlink views and real source paths should deduplicate by real file."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source_dir = root / "vendor" / "agent-canon" / "tools"
            source_dir.mkdir(parents=True)
            (root / "tools").symlink_to(source_dir, target_is_directory=True)
            source = source_dir / "bad.py"
            source.write_text(
                "def helper_value(value: int) -> int:\n    return value\n",
                encoding="utf-8",
            )

            result = self.run_analyzer(
                root,
                "tools",
                "vendor/agent-canon/tools",
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("OOP_READABILITY_FILES=1", result.stdout)
            self.assertEqual(result.stdout.count("module_helper_name"), 1)

    def test_baseline_ref_suppresses_existing_findings_after_line_shift(self) -> None:
        """Hook-style checks should not re-block debt that only moved lines."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.git(root, "init")
            self.git(root, "config", "user.email", "test@example.invalid")
            self.git(root, "config", "user.name", "Test User")
            source = root / "helpers.py"
            source.write_text(
                "def calculate_helper(value: int) -> int:\n    return value\n",
                encoding="utf-8",
            )
            self.commit_all(root)
            source.write_text(
                "\n".join(
                    [
                        "# shifted by an unrelated edit",
                        "def calculate_helper(value: int) -> int:",
                        "    return value",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_analyzer(
                root,
                "--baseline-ref",
                "HEAD",
                str(source),
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("OOP_READABILITY_FINDINGS=0", result.stdout)
            self.assertIn("OOP_READABILITY=pass", result.stdout)

    def test_baseline_ref_keeps_new_findings(self) -> None:
        """A baseline filter should still report newly introduced OOP risks."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.git(root, "init")
            self.git(root, "config", "user.email", "test@example.invalid")
            self.git(root, "config", "user.name", "Test User")
            source = root / "domain.py"
            source.write_text(
                "def domain_value(value: int) -> int:\n    return value + 1\n",
                encoding="utf-8",
            )
            self.commit_all(root)
            source.write_text(
                "\n".join(
                    [
                        "def domain_value(value: int) -> int:",
                        "    return value + 1",
                        "",
                        "def calculate_helper(value: int) -> int:",
                        "    return value",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_analyzer(
                root,
                "--baseline-ref",
                "HEAD",
                str(source),
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("module_helper_name:calculate_helper", result.stdout)
            self.assertIn("OOP_READABILITY=fail", result.stdout)

    def test_cpp_baseline_reads_only_selected_language_and_nonexcluded_sources(
        self,
    ) -> None:
        """A C++ baseline does not retrieve Python or excluded source bytes."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.git(root, "init")
            self.git(root, "config", "user.email", "test@example.invalid")
            self.git(root, "config", "user.name", "Test User")
            source = root / "main.cpp"
            source.write_text("class Runner { public: int run() { return 1; } };\n")
            (root / "excluded.cpp").write_text(
                "class Ignored { public: int run() { return 1; } };\n"
            )
            (root / "unreadable.py").write_bytes(b"\xff\xfe")
            self.commit_all(root)

            real_git = shutil.which("git")
            assert real_git is not None
            log = root / "git-show.log"
            fake_bin = root / "fake-bin"
            fake_bin.mkdir()
            wrapper = fake_bin / "git"
            wrapper.write_text(
                "#!/bin/sh\n"
                f'if [ "$1" = "-C" ] && [ "$3" = "show" ]; then printf \'%s\\n\' "$4" >> {shlex.quote(str(log))}; fi\n'
                f'exec {shlex.quote(str(real_git))} "$@"\n',
                encoding="utf-8",
            )
            wrapper.chmod(0o755)
            result = self.run_cpp_analyzer(
                root,
                "--language",
                "all",
                "--baseline-ref",
                "HEAD",
                "--exclude",
                "excluded.cpp",
                str(source),
                env={"PATH": f"{fake_bin}:{os.environ['PATH']}"},
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            shown = log.read_text(encoding="utf-8").splitlines()
            self.assertEqual(shown, ["HEAD:main.cpp"])

            default = self.run_cpp_analyzer(root, str(source), "--format", "json")
            self.assertEqual(default.returncode, 0, default.stdout + default.stderr)
            self.assertEqual(json.loads(default.stdout)["summary"]["files"], 1)

    def test_all_language_targets_infer_single_or_mixed_target_languages(self) -> None:
        """All mode narrows to explicit targets and keeps explicit mixed targets."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            python_source = root / "model.py"
            python_source.write_text(
                "def value() -> int:\n    return 1\n", encoding="utf-8"
            )
            cpp_source = root / "model.cpp"
            cpp_source.write_text("int value() { return 1; }\n", encoding="utf-8")

            mixed = self.run_analyzer(
                root,
                str(python_source),
                str(cpp_source),
                "--language",
                "all",
                "--format",
                "json",
            )
            self.assertEqual(mixed.returncode, 0, mixed.stdout + mixed.stderr)
            self.assertEqual(json.loads(mixed.stdout)["summary"]["files"], 2)

            implicit = self.run_analyzer(root, "--language", "all", "--format", "json")
            self.assertEqual(implicit.returncode, 0, implicit.stdout + implicit.stderr)
            self.assertEqual(json.loads(implicit.stdout)["summary"]["files"], 2)

            single = self.run_analyzer(
                root,
                str(cpp_source),
                "--language",
                "all",
                "--format",
                "json",
            )
            self.assertEqual(single.returncode, 0, single.stdout + single.stderr)
            self.assertEqual(json.loads(single.stdout)["summary"]["files"], 1)
            self.assertEqual(
                json.loads(single.stdout)["summary"]["scanned_paths"], ["model.cpp"]
            )

    def test_default_language_skips_only_other_language_target_and_sources(
        self,
    ) -> None:
        """A Python entry point with a C++ target does not read Python context."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            cpp_source = root / "model.cpp"
            cpp_source.write_text("int value() { return 1; }\n", encoding="utf-8")
            (root / "unreadable.py").write_bytes(b"\xff\xfe")

            result = self.run_analyzer(root, str(cpp_source), "--format", "json")

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(json.loads(result.stdout)["summary"]["files"], 0)

    def test_invalid_baseline_ref_fails_instead_of_clearing_existing_findings(
        self,
    ) -> None:
        """An invalid comparison ref is reported as an error, not an empty baseline."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.git(root, "init")
            self.git(root, "config", "user.email", "test@example.invalid")
            self.git(root, "config", "user.name", "Test User")
            source = root / "main.cpp"
            source.write_text("class Runner { public: int run() { return 1; } };\n")
            self.commit_all(root)

            result = self.run_cpp_analyzer(
                root, "--baseline-ref", "missing-ref", str(source)
            )

            self.assertEqual(result.returncode, 2)
            self.assertIn("invalid baseline ref missing-ref", result.stderr)

    def test_language_all_analyzes_python_and_cpp_by_suffix(self) -> None:
        """The shared analyzer should select Python and C++ files by suffix."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            python_source = root / "helpers.py"
            python_source.write_text(
                "def helper_value(value: int) -> int:\n    return value\n",
                encoding="utf-8",
            )
            cpp_source = root / "route.cpp"
            cpp_source.write_text(
                "\n".join(
                    [
                        "int route(int* value) {",
                        "  if (value == nullptr) {",
                        "    return 0;",
                        "  }",
                        "  return *value;",
                        "}",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_analyzer(
                root,
                "--language",
                "all",
                str(python_source),
                str(cpp_source),
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertIn(":python:warn:", result.stdout)
            self.assertIn(":cpp:warn:null_runtime_branch:route", result.stdout)

    def test_cpp_unmatched_braces_are_syntax_errors(self) -> None:
        """Unmatched C++ class and function bodies should fail parseability."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "broken.cpp"
            source.write_text(
                "\n".join(
                    [
                        "class Broken {",
                        "public:",
                        "  int value;",
                        "",
                        "int route(int value) {",
                        "  return value;",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn(
                "cpp:error:syntax_error:Broken:evidence=unmatched-brace:contract=parseable-cpp",
                result.stdout,
            )
            self.assertIn(
                "cpp:error:syntax_error:route:evidence=unmatched-brace:contract=parseable-cpp",
                result.stdout,
            )

    def test_cpp_raw_string_fixture_is_not_analyzed_as_product_code(self) -> None:
        """Embedded C++ fixture text should not create product-code findings."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "fixture.cpp"
            source.write_text(
                "\n".join(
                    [
                        'const char* fixture = R"cpp(',
                        "struct FixtureInput {",
                        "  int a;",
                        "  int b;",
                        "  int c;",
                        "};",
                        ')cpp";',
                        "struct RealInput {",
                        "  int a;",
                        "  int b;",
                        "  int c;",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn("FixtureInput", result.stdout)
            self.assertIn("state_heavy_public_surface:RealInput", result.stdout)
            self.assertIn("fixture.cpp:8:cpp", result.stdout)

    def test_cpp_comment_quotes_do_not_mask_real_code(self) -> None:
        """Comment-contained quotes must not suppress later C++ findings."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "comments.cpp"
            source.write_text(
                "\n".join(
                    [
                        "// don't let apostrophes mask the rest of the file",
                        '/* "quoted block comment" stays non-code */',
                        "struct RealInput {",
                        "  int a;",
                        "  int b;",
                        "  int c;",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("state_heavy_public_surface:RealInput", result.stdout)

    def test_cpp_unterminated_literals_do_not_mask_later_real_code(self) -> None:
        """Malformed literals are left visible rather than masking the rest of a file."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "unterminated.cpp"
            source.write_text(
                "\n".join(
                    [
                        'const char* raw = R"cpp(',
                        "struct RealInput {",
                        "  int a;",
                        "  int b;",
                        "  int c;",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("state_heavy_public_surface:RealInput", result.stdout)

    def test_cpp_literal_lines_do_not_trigger_oop_length_finding(self) -> None:
        """OOP readability does not emit line-count findings for functions."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "long_fixture.cpp"
            source.write_text(
                "\n".join(
                    [
                        "int scenario() {",
                        '  const char* fixture = R"ir(',
                        *["  fixture payload" for _ in range(120)],
                        ')ir";',
                        "  return 0;",
                        "}",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_cpp_literal_lines_do_not_trigger_class_length_finding(self) -> None:
        """OOP readability does not emit line-count findings for classes."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "long_fixture_class.cpp"
            source.write_text(
                "\n".join(
                    [
                        "class FixtureOwner {",
                        " private:",
                        '  const char* fixture = R"ir(',
                        *["  fixture payload" for _ in range(120)],
                        ')ir";',
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(
                root,
                str(source),
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_cpp_comment_tokens_inside_literals_do_not_mask_real_code(self) -> None:
        """Literal-contained comment tokens must not suppress later C++ findings."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            source = root / "literal_tokens.cpp"
            source.write_text(
                "\n".join(
                    [
                        'const char* block_marker = "/*";',
                        'const char* line_marker = "http://example.test";',
                        "struct RealInput {",
                        "  int a;",
                        "  int b;",
                        "  int c;",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(source))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("state_heavy_public_surface:RealInput", result.stdout)

    def test_python_redundant_class_uses_dependency_sources(self) -> None:
        """Class redundancy should use incoming construction and type-boundary facts."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            package = root / "package"
            package.mkdir()
            (package / "__init__.py").write_text("", encoding="utf-8")
            (package / "model.py").write_text(
                "\n".join(
                    [
                        "class Projection:",
                        "    def run(self, value: int) -> int:",
                        "        return value",
                        "",
                        "class Port:",
                        "    def run(self, value: int) -> int:",
                        "        return value",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (package / "service.py").write_text(
                "\n".join(
                    [
                        "from .model import Port, Projection",
                        "",
                        "def compute(value: int) -> int:",
                        "    projection = Projection()",
                        "    return projection.run(value)",
                        "",
                        "def accepts_port(port: Port, value: int) -> int:",
                        "    return port.run(value)",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            model = package / "model.py"

            result = self.run_analyzer(root, str(model))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("redundant_class_boundary:Projection", result.stdout)
            self.assertNotIn("redundant_class_boundary:Port", result.stdout)

    def test_python_usage_root_extends_redundant_class_construction_sources(
        self,
    ) -> None:
        """Explicit usage roots should inform selected-file redundant class analysis."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            library = root / "library"
            consumer = root / "consumer"
            library.mkdir()
            consumer.mkdir()
            model = library / "model.py"
            model.write_text(
                "\n".join(
                    [
                        "class Projection:",
                        "    def run(self, value: int) -> int:",
                        "        return value",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (consumer / "consumer.py").write_text(
                "\n".join(
                    [
                        "from model import Projection",
                        "",
                        "def compute(value: int) -> int:",
                        "    projection = Projection()",
                        "    return projection.run(value)",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_analyzer(
                library,
                "--usage-root",
                str(consumer),
                str(model),
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("redundant_class_boundary:Projection", result.stdout)

    def test_python_dependency_module_extends_type_boundary_sources(self) -> None:
        """Importable dependency modules should contribute type-boundary evidence."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            library = root / "library"
            downstream = root / "downstream"
            library.mkdir()
            downstream.mkdir()
            (downstream / "__init__.py").write_text("", encoding="utf-8")
            model = library / "model.py"
            model.write_text(
                "\n".join(
                    [
                        "class Port:",
                        "    def run(self, value: int) -> int:",
                        "        return value",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (downstream / "consumer.py").write_text(
                "\n".join(
                    [
                        "from model import Port",
                        "",
                        "def accepts_port(port: Port, value: int) -> int:",
                        "    return port.run(value)",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_analyzer(
                library,
                "--dependency-module",
                "downstream",
                str(model),
                env={"PYTHONPATH": os.pathsep.join([str(library), str(root)])},
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertNotIn("redundant_class_boundary:Port", result.stdout)

            self.assertIn("OOP_READABILITY=fail", result.stdout)
            self.assertEqual(result.stderr, "")

    def test_cpp_redundant_class_uses_dependency_sources(self) -> None:
        """C++ class redundancy should use construction and type-boundary facts."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            include = root / "include"
            src = root / "src"
            include.mkdir()
            src.mkdir()
            header = include / "api.hpp"
            header.write_text(
                "\n".join(
                    [
                        "struct Projection {",
                        "  int run(int value) const { return value; }",
                        "};",
                        "",
                        "struct Port {",
                        "  int run(int value) const { return value; }",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (src / "consumer.cpp").write_text(
                "\n".join(
                    [
                        '#include "include/api.hpp"',
                        "",
                        "int compute(int value) {",
                        "  Projection projection;",
                        "  return projection.run(value);",
                        "}",
                        "",
                        "int accepts_port(const Port& port, int value) {",
                        "  return port.run(value);",
                        "}",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(root, str(header))

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("redundant_class_boundary:Projection", result.stdout)
            self.assertNotIn("redundant_class_boundary:Port", result.stdout)

    def test_cpp_usage_root_extends_redundant_class_construction_sources(self) -> None:
        """Explicit usage roots should inform selected-file C++ class analysis."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            library = root / "library"
            consumer = root / "consumer"
            library.mkdir()
            consumer.mkdir()
            header = library / "model.hpp"
            header.write_text(
                "\n".join(
                    [
                        "struct Projection {",
                        "  int run(int value) const { return value; }",
                        "};",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (consumer / "consumer.cpp").write_text(
                "\n".join(
                    [
                        '#include "../library/model.hpp"',
                        "",
                        "int compute(int value) {",
                        "  Projection projection{};",
                        "  return projection.run(value);",
                        "}",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_cpp_analyzer(
                library,
                "--usage-root",
                str(consumer),
                str(header),
            )

            self.assertNotEqual(result.returncode, 0)
            self.assertIn("redundant_class_boundary:Projection", result.stdout)

    def test_exclude_skips_vendored_or_report_surfaces(self) -> None:
        """External scans can exclude vendored snapshots and generated reports."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            product = root / "python"
            vendor = root / "vendor" / "agent-canon"
            reports = root / "reports" / "agents"
            product.mkdir()
            vendor.mkdir(parents=True)
            reports.mkdir(parents=True)
            (product / "model.py").write_text(
                "\n".join(
                    [
                        "from dataclasses import dataclass",
                        "",
                        "@dataclass(frozen=True)",
                        "class Result:",
                        "    value: int",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            for path in (vendor / "helpers.py", reports / "helpers.py"):
                path.write_text(
                    "\n".join(
                        [
                            "class DataHelper:",
                            "    @staticmethod",
                            "    def calculate(value):",
                            "        return value",
                            "",
                        ]
                    ),
                    encoding="utf-8",
                )

            result = self.run_analyzer(
                root,
                "--exclude",
                "vendor",
                "--exclude",
                "reports",
                ".",
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("OOP_READABILITY_FILES=1", result.stdout)
            self.assertNotIn("DataHelper", result.stdout)

            markdown = self.run_analyzer(
                root,
                "--exclude",
                "vendor",
                "--exclude",
                "reports",
                "--format",
                "markdown",
                ".",
            )
            self.assertEqual(markdown.returncode, 0, markdown.stdout + markdown.stderr)
            self.assertIn("excluded_patterns: `vendor, reports`", markdown.stdout)
            self.assertIn("## SOLID Principle Signals", markdown.stdout)
            self.assertIn("- `liskov substitution`: 0", markdown.stdout)

    def test_exclude_accepts_wildcard_patterns(self) -> None:
        """External scans can exclude paths matched by a wildcard pattern."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            product = root / "python"
            reports = root / "reports"
            product.mkdir()
            reports.mkdir()
            (product / "model.py").write_text(
                "\n".join(
                    [
                        "from dataclasses import dataclass",
                        "",
                        "@dataclass(frozen=True)",
                        "class Product:",
                        "    value: int",
                        "",
                    ]
                ),
                encoding="utf-8",
            )
            (reports / "helpers.py").write_text(
                "class DataHelper:\n    pass\n",
                encoding="utf-8",
            )

            result = self.run_analyzer(
                root,
                "--exclude",
                "reports/*.py",
                ".",
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("OOP_READABILITY_FILES=1", result.stdout)
            self.assertNotIn("DataHelper", result.stdout)

if __name__ == "__main__":
    unittest.main()
