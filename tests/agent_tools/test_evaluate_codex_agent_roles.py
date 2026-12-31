# @dependency-start
# contract test
# responsibility Keeps one public role-evaluation route and its read-only guards exercised.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs native producer
# upstream design ../../eval/definitions/README.md role eval contract
# @dependency-end
"""Focused CLI checks for the Codex agent role evaluator."""

from __future__ import annotations

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
SCRIPT = PROJECT_ROOT / "tools" / "bin" / "agent-canon"


def run_eval(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [str(SCRIPT), "evaluate-codex-agent-roles", *args],
        cwd=PROJECT_ROOT,
        check=False,
        capture_output=True,
        text=True,
    )


def copy_eval_root(root: Path) -> None:
    shutil.copytree(PROJECT_ROOT / ".codex" / "agents", root / ".codex" / "agents")
    (root / ".codex").mkdir(exist_ok=True)
    shutil.copy2(
        PROJECT_ROOT / ".codex" / "config.toml", root / ".codex" / "config.toml"
    )
    (root / "agents").mkdir()
    shutil.copy2(
        PROJECT_ROOT / "agents" / "model_profiles.toml",
        root / "agents" / "model_profiles.toml",
    )


class CodexAgentRoleEvalTest(unittest.TestCase):
    def test_default_role_eval_passes(self) -> None:
        result = run_eval()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("CODEX_AGENT_ROLE_EVAL=pass", result.stdout)

    def test_evaluator_policy_is_read_only_and_fresh(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            evaluator = root / ".codex" / "agents" / "skill_evaluator.toml"
            evaluator.write_text(
                evaluator.read_text(encoding="utf-8")
                + '\nsandbox_mode = "read-only"\napproval_policy = "never"\n',
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn("CODEX_AGENT_ROLE_EVAL=fail", result.stdout)
            self.assertNotIn("Traceback", result.stderr)

    def test_missing_evaluator_is_reported_without_traceback(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            (root / ".codex" / "agents" / "skill_evaluator.toml").unlink()

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn("CODEX_AGENT_ROLE_EVAL=fail", result.stdout)
            self.assertNotIn("Traceback", result.stderr)


if __name__ == "__main__":
    unittest.main()
