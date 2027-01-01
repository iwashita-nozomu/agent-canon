"""Safety boundaries shared by the bootstrap test modules."""

from __future__ import annotations

import os
import tempfile
from pathlib import Path
from typing import Iterator

import pytest


def pytest_configure(config: pytest.Config) -> None:
    """Keep resident pytest fixtures on the task-owned executable temp mount."""
    runtime_root = os.environ.get("AGENT_CANON_RUNTIME_ROOT", "").strip()
    if not runtime_root:
        return
    root = Path(runtime_root) / "pytest-tmp"
    root.mkdir(parents=True, exist_ok=True)
    root.chmod(0o700)
    tempfile.tempdir = str(root)


@pytest.fixture(scope="session")
def native_cli_input() -> Path:
    """Capture the built API input before each test isolates runtime settings."""
    configured = os.environ.get("AGENT_CANON_CLI")
    assert configured, "AGENT_CANON_CLI must select the built native test input"
    binary = Path(configured).resolve(strict=True)
    assert binary.is_file() and os.access(binary, os.X_OK)
    return binary


@pytest.fixture(autouse=True)
def bootstrap_test_isolation(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> Iterator[None]:
    """Keep scheduler files and lifecycle control inside the current test."""
    xdg_config = tmp_path / "xdg-config"
    fake_bin = tmp_path / "fake-bin"
    fake_bin.mkdir()
    systemctl_log = tmp_path / "systemctl.log"
    fake_systemctl = fake_bin / "systemctl"
    fake_systemctl.write_text(
        "#!/bin/sh\n"
        "set -eu\n"
        'case "$0" in\n'
        '  "$AGENT_CANON_TEST_ROOT"/*) ;;\n'
        "  *) exit 125 ;;\n"
        "esac\n"
        'case "${XDG_CONFIG_HOME:-}" in\n'
        '  "$AGENT_CANON_TEST_ROOT"/*) ;;\n'
        "  *) exit 126 ;;\n"
        "esac\n"
        'printf \'binary\\t%s\\n\' "$0" >> "$AGENT_CANON_TEST_SYSTEMCTL_LOG"\n'
        'printf \'xdg\\t%s\\n\' "$XDG_CONFIG_HOME" >> "$AGENT_CANON_TEST_SYSTEMCTL_LOG"\n'
        'printf \'argv\\t%s\\n\' "$*" >> "$AGENT_CANON_TEST_SYSTEMCTL_LOG"\n'
        'case "$*" in\n'
        '  "--user show-environment") ;;\n'
        '  "--user daemon-reload") ;;\n'
        '  "--user enable --now agent-canon-sync.timer") ;;\n'
        '  "--user disable --now agent-canon-sync.timer") ;;\n'
        '  "--user show agent-canon-sync.timer --property=ActiveState,UnitFileState")\n'
        "    printf '%s\\n' 'ActiveState=inactive' 'UnitFileState=disabled'\n"
        "    ;;\n"
        "  *) exit 127 ;;\n"
        "esac\n",
        encoding="utf-8",
    )
    fake_systemctl.chmod(0o755)
    monkeypatch.setenv("XDG_CONFIG_HOME", str(xdg_config))
    monkeypatch.setenv("AGENT_CANON_TEST_ROOT", str(tmp_path))
    monkeypatch.setenv("AGENT_CANON_TEST_SYSTEMCTL_LOG", str(systemctl_log))
    native_cli = os.environ.get("AGENT_CANON_CLI")
    native_bin = os.environ.get("AGENT_CANON_NATIVE_BIN")
    for key in tuple(os.environ):
        if key.startswith("AGENT_CANON_") and not key.startswith("AGENT_CANON_TEST_"):
            monkeypatch.delenv(key, raising=False)
    if native_cli:
        monkeypatch.setenv("AGENT_CANON_CLI", native_cli)
    if native_bin:
        monkeypatch.setenv("AGENT_CANON_NATIVE_BIN", native_bin)
    monkeypatch.setenv("PATH", f"{fake_bin}{os.pathsep}{os.environ.get('PATH', '')}")
    yield

    if not systemctl_log.exists():
        return
    records = [
        line.split("\t", 1)
        for line in systemctl_log.read_text(encoding="utf-8").splitlines()
    ]
    assert records
    allowed = {
        "--user show-environment",
        "--user daemon-reload",
        "--user enable --now agent-canon-sync.timer",
        "--user disable --now agent-canon-sync.timer",
        "--user show agent-canon-sync.timer --property=ActiveState,UnitFileState",
    }
    for key, value in records:
        if key == "binary":
            assert Path(value).resolve() == fake_systemctl.resolve()
        elif key == "xdg":
            assert Path(value).resolve().is_relative_to(tmp_path.resolve())
        elif key == "argv":
            assert value in allowed
        else:
            pytest.fail(f"unexpected fake systemctl record: {key!r}")
