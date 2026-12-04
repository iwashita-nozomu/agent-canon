"""Regression tests for source-tree runtime-output boundaries."""

from __future__ import annotations

import json
import os
import subprocess
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
AGENT_CANON_CLI = os.environ.get(
    "AGENT_CANON_CLI", str(PROJECT_ROOT / "tools" / "bin" / "agent-canon")
)


class SourceRuntimeBoundaryTest(unittest.TestCase):
    """Runtime reports and logs must not default into the checkout."""

    def test_formal_proof_checker_never_embeds_source_reports_default(self) -> None:
        """Generated checker commands do not point at source reports."""
        result = subprocess.run(
            [
                AGENT_CANON_CLI,
                "formal-proof",
                "--claim",
                "Claim: a value equals itself.",
                "--target",
                "lean",
                "--format",
                "json",
            ],
            cwd=PROJECT_ROOT,
            capture_output=True,
            text=True,
            check=True,
        )
        command = json.loads(result.stdout)["verification_commands"][0]
        self.assertNotIn("reports/", command)
        self.assertIn("${AGENT_CANON_RUNTIME_ROOT}", command)


if __name__ == "__main__":
    unittest.main()
