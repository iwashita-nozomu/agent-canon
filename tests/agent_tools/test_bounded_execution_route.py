"""Behavioral coverage for the catalog-owned bounded execution route."""

# @dependency-start
# contract test
# responsibility Verifies route selection consumes context without executing supplied commands.
# upstream design ../../agents/task_catalog.yaml execution route policy
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs native route selection and CLI
# @dependency-end

from __future__ import annotations

import json
import os
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
AGENT_CANON_CLI = Path(
    os.environ.get("AGENT_CANON_CLI", str(ROOT / "tools/bin/agent-canon"))
)


@pytest.fixture
def context() -> dict[str, object]:
    return {
        "roots": 1,
        "owners": 1,
        "writers": 1,
        "scope_resolved": True,
        "contract_resolved": True,
        "validation": "python -m pytest tests/unit/test_example.py -q",
        "coordination": [],
    }


@pytest.mark.parametrize(
    ("coordination", "expected_route"),
    [([], "bounded_fast_path"), (["dependency"], "coordination")],
)
def test_cli_keeps_execution_context_artifact_free(
    context, tmp_path, coordination, expected_route
):
    # Commands in the oracle are data, not executable authority for this router.
    context["validation"] = "touch must-not-exist"
    context["coordination"] = coordination
    result = subprocess.run(
        [
            str(AGENT_CANON_CLI),
            "route",
            "--root",
            str(ROOT),
            "--area",
            "closeout",
            "--execution-context",
            "-",
            "--format",
            "json",
        ],
        input=json.dumps(context),
        text=True,
        capture_output=True,
        cwd=tmp_path,
        env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
        check=False,
    )
    assert result.returncode == 0, result.stderr
    assert json.loads(result.stdout)["execution_route"] == expected_route
    assert list(tmp_path.iterdir()) == []


def test_non_closeout_selector_rejects_execution_context(context, tmp_path):
    result = subprocess.run(
        [
            str(AGENT_CANON_CLI),
            "route",
            "--root",
            str(ROOT),
            "--area",
            "checks",
            "--execution-context",
            json.dumps(context),
        ],
        capture_output=True,
        text=True,
        cwd=tmp_path,
        check=False,
    )
    assert result.returncode == 2
    assert "requires --area closeout" in result.stderr
