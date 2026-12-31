"""Tests for AgentCanon repository structure contract checks."""

# @dependency-start
# contract test
# responsibility Tests path existence/kind comparison without duplicating responsibility owner/class.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/repo_structure_contract.rs compares repo trees with contract profiles
# upstream design ../../documents/structure/repo-structure-contract.toml defines expected repository structure profiles
# upstream design ../../responsibility-scope.toml owns path owner and class
# @dependency-end

from __future__ import annotations

import subprocess
import os
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
CONTRACT = PROJECT_ROOT / "documents" / "structure" / "repo-structure-contract.toml"


class RepoStructureContractTest(unittest.TestCase):
    """Exercise structure contract validation."""

    def run_checker(self, root: Path, *args: str) -> subprocess.CompletedProcess[str]:
        """Run the checker against a fixture root."""
        return subprocess.run(
            [
                os.environ["AGENT_CANON_CLI"],
                "repo-structure-contract",
                "--root",
                str(root),
                "--contract",
                str(CONTRACT),
                *args,
            ],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
        )

    def test_standalone_fixture_passes(self) -> None:
        """A minimal standalone AgentCanon shape should satisfy the contract."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_standalone_fixture(root)
            self.assertFalse((root / "tools" / "user").exists())

            result = self.run_checker(root, "--profile", "agent_canon_standalone")

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("REPO_STRUCTURE=pass", result.stdout)
            self.assertIn(
                "REPO_STRUCTURE_PROFILE=agent_canon_standalone", result.stdout
            )

    def test_missing_required_path_fails(self) -> None:
        """Missing required paths should be reported as errors."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_standalone_fixture(root)
            (root / "tools" / "catalog.yaml").unlink()

            result = self.run_checker(root, "--profile", "agent_canon_standalone")

            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(
                "REPO_STRUCTURE_FINDING=error:required_path:tools/catalog.yaml:missing-file",
                result.stdout,
            )

    def write_standalone_fixture(self, root: Path) -> None:
        """Create the minimal standalone structure required by the contract."""
        for file_path in [
            "README.md",
            "ROOT_AGENTS.md",
            "AGENTS.md",
            "agents/TASK_WORKFLOWS.md",
            "templates/README.md",
            "documents/rule/README.md",
            "documents/rule/naming.md",
            "documents/rule/directory-structure.md",
            "documents/runtime/shared-runtime-surfaces.toml",
            "documents/structure/repo-structure-contract.toml",
            "tools/catalog.yaml",
            "tools/runtime/dispatch/agent-canon/Cargo.toml",
            "eval/definitions/README.md",
        ]:
            self.write_file(root, file_path, f"{file_path}\n")
        for dir_path in [
            "agents/skills",
            "agents/internal-routines",
            "agents/workflows",
            "agents/canonical",
            "documents/rule",
            "documents/tools",
            "tools/agent",
            "tools/analysis",
            "tools/repository",
            "tools/runtime",
            "tools/validation",
            "tools/internal",
            "tools/ci",
            "tests/agent_tools",
            "documents/notes/knowledge",
            "documents/notes",
            "issues",
        ]:
            (root / dir_path).mkdir(parents=True, exist_ok=True)

    def write_file(self, root: Path, relative: str, text: str) -> None:
        """Write one fixture file."""
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    unittest.main()
