"""Tests for tool/convention drift checker."""

# @dependency-start
# contract test
# responsibility Tests tool/convention drift checker behavior.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_drift.rs native checker
# upstream design ../../documents/design/dependency-manifest-design.md manifest trace map
# @dependency-end

from __future__ import annotations

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
AGENT_CANON_CLI = os.environ.get("AGENT_CANON_CLI")


class CheckToolConventionDriftTest(unittest.TestCase):
    """Exercise the tool/convention drift checker."""

    def run_checker(self, root: Path, *args: str) -> subprocess.CompletedProcess[str]:
        """Run the actual native checker against a fixture root."""
        if not AGENT_CANON_CLI:
            raise RuntimeError(
                "AGENT_CANON_CLI must select the current native executable"
            )
        return subprocess.run(
            [AGENT_CANON_CLI, "tool-drift", "--root", str(root), *args],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
        )

    def test_checker_queries_all_nodes_for_bounded_fixture(self) -> None:
        """The native checker completes its all-source query without graph state."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)

            result = self.run_checker(
                root, "--contract", "tool_catalog", "--format", "json"
            )
            self.assertFalse((root / ".agent-canon").exists())

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report["status"], "pass")
        self.assertEqual(report["findings"], [])

    def test_projected_graph_paths_match_logical_contract_paths(self) -> None:
        """Source and target paths from projected roots match logical contracts."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            tool_path = (
                "tools/agent-canon/validation/semantic/convention/"
                "check_convention_compliance.py"
            )
            self.write_file(
                root,
                tool_path,
                "# @dependency-start\n"
                "# contract tool\n"
                "# responsibility Exercises projected path identity.\n"
                "# upstream design ../../../../../vendor/agent-canon/agents/canonical/"
                "CODEX_COMPLETION.md projected target\n"
                "# @dependency-end\n",
            )
            self.write_file(
                root,
                "vendor/agent-canon/agents/canonical/CODEX_COMPLETION.md",
                "# Projected completion contract\n",
            )

            result = self.run_checker(root, "--contract", "convention_compliance")

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertNotIn(
            "missing-manifest-link:convention_compliance:"
            "tools/runtime/dispatch/agent-canon/src/convention_compliance.rs:"
            "agents/canonical/CODEX_COMPLETION.md",
            result.stdout,
        )

    def test_missing_manifest_link_fails(self) -> None:
        """A required tool/document relationship must be in a manifest."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_convention_contract(root)
            tool = (
                root / "tools/runtime/dispatch/agent-canon/src/convention_compliance.rs"
            )
            tool.write_text(
                tool.read_text(encoding="utf-8").replace(
                    "// upstream design ../../../../../agents/canonical/CODEX_COMPLETION.md completion evidence\n",
                    "",
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "convention_compliance")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn("TOOL_CONVENTION_DRIFT=fail", result.stdout)
            self.assertIn(
                "missing-manifest-link:convention_compliance:"
                "tools/runtime/dispatch/agent-canon/src/convention_compliance.rs:"
                "agents/canonical/CODEX_COMPLETION.md",
                result.stdout,
            )
            self.assertNotIn(
                ".codex/personal/skills/agent-orchestration/SKILL.md", result.stdout
            )

    def test_tool_rejection_preflight_checks_communication_protocol(self) -> None:
        """The preflight contract retains its communication-protocol requirement."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_rejection_preflight_contract(root)
            protocol = root / "agents" / "COMMUNICATION_PROTOCOL.md"
            protocol.write_text(
                protocol.read_text(encoding="utf-8").replace(
                    "responsibility_scope",
                    "missing-scope-policy",
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "tool_rejection_preflight")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-required-text:tool_rejection_preflight:"
                "agents/COMMUNICATION_PROTOCOL.md:"
                "missing-responsibility-scope-preflight-protocol",
                result.stdout,
            )

    def test_responsibility_scope_contract_uses_native_owner(self) -> None:
        """The scope contract follows the current Rust CLI owner, not the retired script."""
        source_path = "tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs"
        source = (PROJECT_ROOT / source_path).read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_file(root, source_path, source)
            for relative in (
                "responsibility-scope.toml",
                "templates/documents/responsibility-scope.template.toml",
                "documents/design/responsibility-scope-management.md",
                "documents/structure/repo-structure-contract.toml",
                "tools/catalog.yaml",
                "tools/README.md",
                "documents/tools/README.md",
                "tools/runtime/dispatch/agent-canon/src/main.rs",
                "tests/agent_tools/test_responsibility_scope.py",
            ):
                self.write_file(root, relative, "fixture\n")

            result = self.run_checker(
                root, "--contract", "responsibility_scope", "--format", "json"
            )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(json.loads(result.stdout)["findings"], [])
        self.assertFalse(
            (
                root
                / "tools/validation/semantic/responsibility/responsibility_scope.py"
            ).exists()
        )

    def test_kind_mismatch_is_reported(self) -> None:
        """Reverse manifest edges must not contradict the direct edge kind."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_convention_contract(root)
            target = root / "documents" / "conventions" / "README.md"
            target.write_text(
                "\n".join(
                    [
                        "<!--",
                        "@dependency-start",
                        "responsibility Defines convention index.",
                        "downstream environment ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs checker",
                        "@dependency-end",
                        "-->",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "convention_compliance")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn("kind-mismatch:convention_compliance", result.stdout)
            self.assertIn("upstream design != downstream environment", result.stdout)

    def test_reverse_required_link_fails_when_only_direct_edge_exists(self) -> None:
        """A bidirectional contract reports a missing reverse manifest edge."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            catalog = root / "tools" / "catalog.yaml"
            catalog.write_text(
                "\n".join(
                    [
                        "# @dependency-start",
                        "# responsibility Defines fixture tool catalog.",
                        "# upstream design README.md fixture anchor",
                        "# @dependency-end",
                        "",
                        "version: 1",
                        "entries: []",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "tool_catalog")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-reverse-manifest-link:tool_catalog:"
                "tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs:tools/catalog.yaml",
                result.stdout,
            )

    def test_pr_check_command_backslash_space_tab_is_not_a_continuation(self) -> None:
        """Malformed backslash continuation after command lines is rejected for all gate checks."""
        continuation_suffixes = (" \\ \n", " \\\t\n")
        gates = [
            (
                "generated_artifact_guard",
                '"${cli}" generated-artifact-guard --root "${WORKSPACE_ROOT}"',
                "missing-generated-artifact-pr-guard",
                '"${cli}" generated-artifact-guard',
                '--root "${WORKSPACE_ROOT}"',
            ),
        ]
        for (
            contract,
            canonical_command,
            detail,
            command_prefix,
            command_tail,
        ) in gates:
            for suffix_name, suffix in (
                ("space", continuation_suffixes[0]),
                ("tab", continuation_suffixes[1]),
            ):
                with self.subTest(contract=contract, detail=detail, suffix=suffix_name):
                    with tempfile.TemporaryDirectory() as tmp_dir:
                        root = Path(tmp_dir)
                        self.write_agent_canon_pr_contract(root)
                        script = (
                            root
                            / "tools"
                            / "validation"
                            / "ci"
                            / "checks"
                            / "check_agent_canon_pr.sh"
                        )
                        malformed = script.read_text(encoding="utf-8").replace(
                            canonical_command,
                            command_prefix + suffix + f"  {command_tail}",
                        )
                        script.write_text(malformed, encoding="utf-8")

                        result = self.run_checker(root, "--contract", contract)

                        self.assertEqual(
                            result.returncode, 1, result.stdout + result.stderr
                        )
                        self.assertIn(
                            f"missing-required-command:{contract}:"
                            "tools/validation/ci/checks/check_agent_canon_pr.sh:"
                            f"{detail}",
                            result.stdout,
                        )

    def test_pr_check_must_run_github_workflow_checker(self) -> None:
        """The PR script retains its native GitHub workflow check."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_agent_canon_pr_contract(root)
            script = (
                root
                / "tools"
                / "validation"
                / "ci"
                / "checks"
                / "check_agent_canon_pr.sh"
            )
            text = script.read_text(encoding="utf-8").replace(
                '"${cli}" check-github-workflows --root "${WORKSPACE_ROOT}"\n',
                "",
            )
            script.write_text(text, encoding="utf-8")

            result = self.run_checker(root, "--contract", "github_pr_flow")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-required-text:github_pr_flow:"
                "tools/validation/ci/checks/check_agent_canon_pr.sh:"
                "missing-github-workflow-check",
                result.stdout,
            )

    def test_pr_script_does_not_require_moved_runtime_alignment(self) -> None:
        """Runtime alignment belongs to the static-gate runner, not this script."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_agent_canon_pr_contract(root)

            result = self.run_checker(
                root, "--contract", "github_pr_flow", "--format", "json"
            )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(json.loads(result.stdout)["findings"], [])

    def test_static_gate_runner_must_run_agent_runtime_alignment(self) -> None:
        """The standalone PR gate retains runtime alignment in its current owner."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_standalone_static_gate_contract(root)
            script = (
                root
                / "tools"
                / "validation"
                / "ci"
                / "runners"
                / "run_standalone_static_gate_unit.sh"
            )
            text = script.read_text(encoding="utf-8").replace(
                '  "${AGENT_CANON_CLI}" check-agent-runtime-alignment --root "${ROOT}"\n',
                "",
            )
            script.write_text(text, encoding="utf-8")

            result = self.run_checker(root, "--contract", "agent_canon_pr_check")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-required-text:agent_canon_pr_check:"
                "tools/validation/ci/runners/run_standalone_static_gate_unit.sh:"
                "missing-agent-runtime-alignment-static-gate",
                result.stdout,
            )

    def test_static_gate_runner_must_run_convention_checker(self) -> None:
        """The standalone unit keeps convention checks in its current owner."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_standalone_static_gate_contract(root)
            script = (
                root
                / "tools"
                / "validation"
                / "ci"
                / "runners"
                / "run_standalone_static_gate_unit.sh"
            )
            text = script.read_text(encoding="utf-8").replace(
                '  "${AGENT_CANON_CLI}" check-convention-compliance \\\n'
                '    --root "${ROOT}" --format json\n',
                "",
            )
            script.write_text(text, encoding="utf-8")

            result = self.run_checker(root, "--contract", "agent_canon_pr_check")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-required-text:agent_canon_pr_check:"
                "tools/validation/ci/runners/run_standalone_static_gate_unit.sh:"
                "missing-convention-compliance-static-gate",
                result.stdout,
            )

    def test_pr_check_must_run_generated_artifact_guard(self) -> None:
        """The AgentCanon PR check must reject regenerated report leftovers."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_agent_canon_pr_contract(root)
            script = (
                root
                / "tools"
                / "validation"
                / "ci"
                / "checks"
                / "check_agent_canon_pr.sh"
            )
            text = script.read_text(encoding="utf-8").replace(
                '"${cli}" generated-artifact-guard --root "${WORKSPACE_ROOT}"\n',
                "",
            )
            script.write_text(text, encoding="utf-8")

            result = self.run_checker(root, "--contract", "generated_artifact_guard")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "missing-required-command:generated_artifact_guard:"
                "tools/validation/ci/checks/check_agent_canon_pr.sh:"
                "missing-generated-artifact-pr-guard",
                result.stdout,
            )

    def test_catalog_stale_entry_fails(self) -> None:
        """The drift checker catches stale structured catalog entries."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            catalog = root / "tools" / "catalog.yaml"
            catalog.write_text(
                catalog.read_text(encoding="utf-8").replace(
                    "tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs",
                    "tools/agent_tools/missing_tool.py",
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "tool_catalog")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "stale-catalog-entry:tool_catalog:"
                "tools/agent_tools/missing_tool.py:missing-path",
                result.stdout,
            )

    def test_catalog_additional_yaml_document_is_rejected(self) -> None:
        """The catalog loader rejects extra YAML documents instead of ignoring them."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            catalog = root / "tools" / "catalog.yaml"
            catalog.write_text(
                catalog.read_text(encoding="utf-8")
                + "\n---\nversion: 1\nentries: []\n",
                encoding="utf-8",
            )

            result = self.run_checker(
                root, "--contract", "tool_catalog", "--format", "json"
            )

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertIn("expected a single YAML document", result.stderr)

    def test_catalog_retired_legacy_fails(self) -> None:
        """Legacy provenance entries and directories are rejected."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            self.write_file(root, "tools/legacy/example/README.md", "legacy\n")
            catalog = root / "tools" / "catalog.yaml"
            catalog.write_text(
                catalog.read_text(encoding="utf-8")
                + "\n".join(
                    [
                        "  - id: legacy-example",
                        "    path: tools/legacy/example",
                        "    status: legacy_provenance",
                        "    callable_by_default: false",
                        "    default_wiring:",
                        "      ci: false",
                        "      pr_check: false",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "tool_catalog")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "retired-legacy-tool:tool_catalog:"
                "tools/legacy/example:legacy-tools-are-retired",
                result.stdout,
            )
            self.assertIn(
                "retired-legacy-tool:tool_catalog:tools/legacy:legacy-directory-present",
                result.stdout,
            )

    def test_orphaned_legacy_token_tool_file_fails(self) -> None:
        """Uncataloged legacy-like tool files must not survive drift checks."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            self.write_file(root, "tools/search_legacy.py", "print('retired')\n")

            result = self.run_checker(root, "--contract", "tool_catalog")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "retired-legacy-tool:tool_catalog:"
                "tools/search_legacy.py:legacy-tools-are-retired",
                result.stdout,
            )

    def test_cataloged_legacy_token_tool_file_is_not_double_reported(self) -> None:
        """Cataloged retired tool files should produce one catalog finding."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_tool_catalog_contract(root)
            self.write_file(root, "tools/legacysearch.py", "print('retired')\n")
            catalog = root / "tools" / "catalog.yaml"
            catalog.write_text(
                catalog.read_text(encoding="utf-8")
                + "\n".join(
                    [
                        "  - id: legacysearch",
                        "    path: tools/legacysearch.py",
                        "    status: canonical",
                        "    callable_by_default: false",
                        "    default_wiring:",
                        "      ci: false",
                        "      pr_check: false",
                        "",
                    ]
                ),
                encoding="utf-8",
            )

            result = self.run_checker(root, "--contract", "tool_catalog")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertEqual(result.stdout.count("tools/legacysearch.py"), 1)
            self.assertIn(
                "retired-legacy-tool:tool_catalog:"
                "tools/legacysearch.py:legacy-tools-are-retired",
                result.stdout,
            )

    def write_file(self, root: Path, relative: str, text: str) -> None:
        """Write one fixture file."""
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def write_plain_manifest(self, root: Path, relative: str) -> None:
        """Write one non-isolated placeholder manifest."""
        self.write_file(
            root,
            relative,
            "\n".join(
                [
                    "<!--",
                    "@dependency-start",
                    "responsibility Provides a fixture target.",
                    "upstream design README.md fixture anchor",
                    "@dependency-end",
                    "-->",
                    "",
                ]
            ),
        )

    def write_convention_contract(self, root: Path) -> None:
        """Write fixtures for the convention-compliance contract."""
        self.write_file(root, "README.md", "# Fixture\n")
        self.write_file(
            root,
            "tools/runtime/dispatch/agent-canon/src/convention_compliance.rs",
            "\n".join(
                [
                    "// @dependency-start",
                    "// responsibility Checks convention compliance.",
                    "// upstream design ../../../../../documents/conventions/README.md conventions",
                    "// upstream design ../../../../../agents/canonical/CODEX_COMPLETION.md completion evidence",
                    "// upstream design ../../../../../documents/codex/codex-configuration-reference.md Codex configuration",
                    "// upstream design ../../../../../documents/conventions/coding-conventions-house-style.md source style",
                    "// upstream design ../../../../../.codex/README.md runtime hook behavior",
                    "// upstream design ../../../../catalog.yaml tool catalog",
                    "// upstream implementation ../../../../validation/semantic/convention/convention_compliance_contracts.toml marker contracts",
                    "// upstream implementation skill_frontmatter.rs skill frontmatter",
                    "// downstream implementation ../../../../validation/ci/runners/run_all_checks.sh ci",
                    "// downstream implementation tool_drift.rs drift gate",
                    "// downstream implementation ../../../../../tests/agent_tools/test_check_convention_compliance.py tests",
                    "// @dependency-end",
                    "",
                ]
            ),
        )
        for relative in [
            "documents/conventions/README.md",
            "agents/canonical/CODEX_COMPLETION.md",
            "documents/codex/codex-configuration-reference.md",
            "documents/conventions/coding-conventions-house-style.md",
            ".codex/README.md",
            "tools/catalog.yaml",
            "tools/validation/semantic/convention/convention_compliance_contracts.toml",
            "tools/runtime/dispatch/agent-canon/src/skill_frontmatter.rs",
            "tools/validation/ci/runners/run_all_checks.sh",
            "tools/runtime/dispatch/agent-canon/src/tool_drift.rs",
            "tests/agent_tools/test_check_convention_compliance.py",
        ]:
            self.write_plain_manifest(root, relative)

    def write_tool_rejection_preflight_contract(self, root: Path) -> None:
        """Write fixtures for the tool rejection preflight contract."""
        self.write_file(
            root,
            "tools/runtime/dispatch/agent-canon/src/tool_rejection_preflight.rs",
            "\n".join(
                [
                    "# @dependency-start",
                    "# responsibility Prechecks edit-time risk class.",
                    "# upstream design ../../../../../agents/COMMUNICATION_PROTOCOL.md protocol",
                    "# upstream design ../../../../../agents/skills/codex-task-workflow.md workflow",
                    "# upstream implementation responsibility_scope.rs scope",
                    "# upstream design ../../../../../tools/README.md tool entrypoints",
                    "# upstream design ../../../../../documents/tools/README.md user-facing routes",
                    "# downstream implementation ../../../../../tests/agent_tools/test_tool_rejection_preflight.py scope preflight",
                    "# @dependency-end",
                    "",
                ]
            ),
        )
        for relative in [
            "agents/COMMUNICATION_PROTOCOL.md",
            "agents/skills/codex-task-workflow.md",
            "tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs",
            "tools/README.md",
            "documents/tools/README.md",
            "tests/agent_tools/test_tool_rejection_preflight.py",
        ]:
            if relative == "agents/COMMUNICATION_PROTOCOL.md":
                snippet = "`responsibility_scope` gate records"
                self.write_file(
                    root,
                    relative,
                    "\n".join(
                        [
                            "<!--",
                            "@dependency-start",
                            "responsibility Provides preflight fixture.",
                            "upstream design README.md fixture anchor",
                            "@dependency-end",
                            "-->",
                            snippet,
                            "",
                        ]
                    ),
                )
            elif relative.endswith(".rs"):
                self.write_file(
                    root,
                    relative,
                    "\n".join(
                        [
                            "// @dependency-start",
                            "// responsibility Provides a native scope fixture.",
                            "// upstream design README.md fixture anchor",
                            "// @dependency-end",
                            "",
                        ]
                    ),
                )
            else:
                self.write_plain_manifest(root, relative)

    def write_agent_canon_pr_contract(self, root: Path) -> None:
        """Write fixtures for the native AgentCanon PR script contract."""
        self.write_file(root, "README.md", "# Fixture\n")
        self.write_file(
            root,
            "tools/validation/ci/checks/check_agent_canon_pr.sh",
            "\n".join(
                [
                    "# @dependency-start",
                    "# responsibility Checks AgentCanon PR workflow and artifact readiness.",
                    "# upstream design ../../../README.md shared automation index",
                    "# upstream design ../../../../agents/skills/agent-canon-update.md source PR workflow",
                    "# upstream design ../../../../.github/PULL_REQUEST_TEMPLATE.md standalone PR checklist",
                    "# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_paths.rs runtime path validation",
                    "# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_boundary.rs output boundary",
                    "# upstream implementation ../../../runtime/dispatch/agent-canon/src/report_artifact_checks.rs artifact guard",
                    "# upstream implementation ../../../runtime/dispatch/agent-canon/src/github_workflow_check.rs workflow checks",
                    "# @dependency-end",
                    'cli="${CANON_TOOLS_ROOT}/bin/agent-canon"',
                    '"${cli}" check-github-workflows --root "${WORKSPACE_ROOT}"',
                    '"${cli}" docs check',
                    '"${cli}" generated-artifact-guard --root "${WORKSPACE_ROOT}"',
                    "",
                ]
            ),
        )
        for relative in [
            "agents/skills/agent-canon-update.md",
            ".github/PULL_REQUEST_TEMPLATE.md",
            "tools/runtime/dispatch/agent-canon/src/runtime_paths.rs",
            "tools/runtime/dispatch/agent-canon/src/runtime_boundary.rs",
            "tools/runtime/dispatch/agent-canon/src/report_artifact_checks.rs",
            "tools/runtime/dispatch/agent-canon/src/github_workflow_check.rs",
        ]:
            self.write_plain_manifest(root, relative)

    def write_standalone_static_gate_contract(self, root: Path) -> None:
        """Write fixtures for the current standalone static-gate unit owner."""
        self.write_agent_canon_pr_contract(root)
        self.write_file(
            root,
            "tools/validation/ci/runners/run_standalone_static_gate_unit.sh",
            "\n".join(
                [
                    "# @dependency-start",
                    "# responsibility Runs one standalone static-gate execution unit.",
                    "# upstream design ../../../../documents/runtime/runtime-profiles-and-check-matrix.md validation routing",
                    "# upstream implementation ./run_all_checks.sh full-check body",
                    "# downstream implementation ../checks/check_agent_canon_pr.sh manual full route",
                    "# downstream implementation ../../../../.github/workflows/agent-canon-static-gates.yml CI route",
                    "# @dependency-end",
                    "run_contracts() {",
                    '  "${AGENT_CANON_CLI}" check-agent-runtime-alignment --root "${ROOT}"',
                    '  "${AGENT_CANON_CLI}" check-convention-compliance \\',
                    '    --root "${ROOT}" --format json',
                    "}",
                    "",
                ]
            ),
        )
        for relative in [
            "documents/runtime/runtime-profiles-and-check-matrix.md",
            "tools/validation/ci/runners/run_all_checks.sh",
            "tools/validation/ci/checks/check_agent_canon_pr.sh",
            ".github/workflows/agent-canon-static-gates.yml",
        ]:
            self.write_file(root, relative, "fixture\n")

    def write_tool_catalog_contract(self, root: Path) -> None:
        """Write fixtures for the tool catalog contract."""
        self.write_file(root, "README.md", "# Fixture\n")
        self.write_file(
            root,
            "tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs",
            "\n".join(
                [
                    "# @dependency-start",
                    "# responsibility Validates tool catalog.",
                    "# upstream design ../../../../../../tools/catalog.yaml catalog",
                    "# upstream design ../../../../../../tools/README.md tool docs",
                    "# upstream design ../../../../../../documents/tools/README.md root docs",
                    "# upstream design ../../../../../../documents/tools/tool-docs.toml docs map",
                    "# upstream design ../../../../../../documents/tools/repo-local-tool-imports.md imports",
                    "# downstream implementation ../../../../../../tools/validation/ci/runners/run_all_checks.sh ci",
                    "# downstream implementation ../../../../../../tests/agent_tools/test_tool_catalog.py tests",
                    "# @dependency-end",
                    "",
                ]
            ),
        )
        self.write_file(
            root,
            "tools/catalog.yaml",
            "\n".join(
                [
                    "# @dependency-start",
                    "# responsibility Defines fixture tool catalog.",
                    "# downstream implementation runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs checker",
                    "# @dependency-end",
                    "",
                    "version: 1",
                    "entries:",
                    "  - id: tool-catalog",
                    "    path: tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs",
                    "    status: canonical",
                    "",
                ]
            ),
        )
        for relative in [
            "tools/README.md",
            "documents/tools/README.md",
            "documents/tools/tool-docs.toml",
            "documents/tools/repo-local-tool-imports.md",
            "tools/validation/ci/runners/run_all_checks.sh",
            "tests/agent_tools/test_tool_catalog.py",
        ]:
            self.write_file(
                root,
                relative,
                "\n".join(
                    [
                        "<!--",
                        "@dependency-start",
                        "responsibility Provides tool catalog fixture.",
                        "upstream design README.md fixture anchor",
                        "downstream implementation tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs checker",
                        "@dependency-end",
                        "-->",
                        "tools/catalog.yaml",
                        "tool_catalog.rs",
                        "tool-docs.toml",
                        "",
                    ]
                ),
            )


if __name__ == "__main__":
    unittest.main()
