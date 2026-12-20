"""Regression tests for tools that publish only to the explicit runtime root."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PROJECT_ROOT))
DEPENDENCY_REVIEW = (
    PROJECT_ROOT
    / "tools"
    / "analysis"
    / "dependencies"
    / "run_repo_dependency_review.sh"
)



def clean_runtime_environment() -> dict[str, str]:
    """Return an environment without legacy source-output selectors."""
    environment = os.environ.copy()
    for key in (
        "AGENT_CANON_RUNTIME_ROOT",
        "AGENT_CANON_CONTROL_PARENT_ROOT",
        "AGENT_CANON_PARENT_ROOT",
        "AGENT_CANON_CONTAINER_LIFECYCLE_RECEIPT",
    ):
        environment.pop(key, None)
    return environment


def test_dependency_review_fails_without_explicit_runtime_root() -> None:
    """Reject source-local execution before any write."""
    result = subprocess.run(
        ["bash", str(DEPENDENCY_REVIEW), "--root", str(PROJECT_ROOT)],
        cwd=PROJECT_ROOT,
        env=clean_runtime_environment(),
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 2
    assert "runtime_root_required" in result.stderr
