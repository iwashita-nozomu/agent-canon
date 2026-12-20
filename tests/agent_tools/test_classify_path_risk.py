"""Tests for the native path/risk check matrix classifier."""

# @dependency-start
# contract test
# responsibility Tests representative native path-risk profiles and their stable reasons/checks.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/classify_path_risk.rs classifies changed paths.
# upstream design ../../documents/runtime/runtime-profiles-and-check-matrix.md defines risk/check routing.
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


class ClassifyPathRiskTest(unittest.TestCase):
    """Validate representative path-risk profiles through the native CLI."""

    def run_selector(self, *args: str) -> subprocess.CompletedProcess[str]:
        """Use the explicitly selected native executable for the public command."""
        self.assertIsNotNone(
            AGENT_CANON_CLI,
            "AGENT_CANON_CLI must select the current native executable",
        )
        return subprocess.run(
            [str(AGENT_CANON_CLI), "classify-path-risk", *args],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
        )

    def test_paths_file_normalization_and_stable_deduplication(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            paths_file = Path(temporary) / "changed-paths.txt"
            paths_file.write_text(
                "./documents/example.md\ndocuments/example.md\n\n./tools/unknown.sh\n",
                encoding="utf-8",
            )
            result = self.run_selector(
                "--paths-file",
                str(paths_file),
                "--format",
                "json",
            )
        self.assertEqual(result.returncode, 0, result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(payload["paths"], ["documents/example.md", "tools/unknown.sh"])


if __name__ == "__main__":
    unittest.main()
