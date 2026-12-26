"""Regression cases for automatic delivery and acknowledged spool cleanup."""

from __future__ import annotations

import os
import shlex
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
ADAPTER = ROOT / "bootstrap/host/lifecycle/entrypoint.sh"


def run_adapter(tmp_path: Path, script: str) -> subprocess.CompletedProcess[str]:
    """Use the real shell owner with only external operations substituted."""
    state = tmp_path / "state"
    state.mkdir(exist_ok=True)
    return subprocess.run(
        ["bash", "-c", f"source {shlex.quote(str(ADAPTER))}\n{script}"],
        env={
            **os.environ,
            "HOME": str(tmp_path),
            "AGENT_CANON_NATIVE_BIN": "",
            "AGENT_CANON_CLI": "",
            "AGENT_CANON_STATE_ROOT": str(state),
            "AGENT_CANON_RUNTIME_ROOT": str(tmp_path),
            "AGENT_CANON_REPOSITORY_ROOT": str(tmp_path),
            "AGENT_CANON_PRIVATE_LOG_ROOT": str(tmp_path / "private-log"),
            "TEST_CALLS": str(tmp_path / "calls"),
        },
        check=False,
        capture_output=True,
        text=True,
    )


@pytest.mark.parametrize("fetch_status", [0, 1])
def test_source_sync_attempts_pending_delivery_independently(
    tmp_path: Path, fetch_status: int
) -> None:
    """Pending logs are delivered even when fetching the source fails."""
    archive_cli = tmp_path / "tools/bin/agent-canon"
    archive_cli.parent.mkdir(parents=True)
    archive_cli.write_text(
        "#!/usr/bin/env bash\n"
        "if [[ ${1:-} == --version ]]; then exit 0; fi\n"
        "[[ ${1:-} == runtime-log-archive-git ]] || exit 98\n"
        "printf 'archive-sync\\n' >> \"$TEST_CALLS\"\n",
        encoding="utf-8",
    )
    archive_cli.chmod(0o755)
    result = run_adapter(
        tmp_path,
        r"""
_agent_canon_source_sync_write() { :; }
_agent_canon_install_global_links() { :; }
_agent_canon_update_native_cli() { :; }
git() {
  case "$3" in
    fetch) return FETCH_STATUS ;;
    rev-parse) printf '1111111111111111111111111111111111111111\n' ;;
    checkout) return 0 ;;
    *) return 99 ;;
  esac
}
_agent_canon_sync_operation
""".replace("FETCH_STATUS", str(fetch_status)),
    )
    calls = tmp_path / "calls"
    assert calls.exists(), result.stderr
    expected = ["archive-sync"]
    assert calls.read_text().splitlines() == expected
    assert result.returncode == (0 if fetch_status == 0 else 2), result.stderr
