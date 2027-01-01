"""Checks for the host-only bootstrap adapter boundary."""

from __future__ import annotations

import json
import os
import shlex
import subprocess
from pathlib import Path

import pytest


ROOT = Path(__file__).resolve().parents[2]
BOOTSTRAP = ROOT / "bootstrap.sh"


@pytest.mark.parametrize("link_kind", ["runtime", "private-log"])
def test_symlinked_control_paths_are_rejected_before_runtime_creation(
    tmp_path: Path, link_kind: str
) -> None:
    """Symlinked runtime and private-log paths cannot redirect bootstrap writes."""
    repository = tmp_path / "agent-canon"
    control = tmp_path / "control"
    outside = tmp_path / "outside"
    repository.mkdir()
    control.mkdir()
    outside.mkdir()
    (outside / "sentinel").write_text("untouched\n", encoding="utf-8")
    link = control / ".runtime" if link_kind == "runtime" else tmp_path / "agent-canon-log"
    link.symlink_to(outside, target_is_directory=True)
    completed = subprocess.run(
        [
            str(BOOTSTRAP),
            "--repository-root",
            str(repository),
            "--control-parent-root",
            str(control),
            "status",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "AGENT_CANON_DOCKER": "missing-docker",
        },
    )

    assert completed.returncode == 2
    assert json.loads(completed.stderr)["code"] == "symlink_path_rejected"
    assert (outside / "sentinel").read_text(encoding="utf-8") == "untouched\n"
    assert link.is_symlink()
    assert not (repository / ".runtime").exists()
    assert not (control / "container-state").exists()
    if link_kind == "runtime":
        assert not (outside / "container-state").exists()


def test_distribution_install_uninstall_without_docker(tmp_path: Path, native_cli_input: Path) -> None:
    home = tmp_path / "home"
    local_bin = home / ".local/bin"
    local_bin.mkdir(parents=True)
    # This fixture isolates the link lifecycle from tool downloads.
    mise = local_bin / "mise"
    mise.write_text('#!/bin/sh\ncase "$1" in install) exit 0;; which) echo /bin/true;; *) exit 1;; esac\n')
    mise.chmod(0o755)
    codex_home = tmp_path / "other-codex"
    codex_home.mkdir()
    trace = tmp_path / "docker.calls"
    docker = tmp_path / "docker"
    docker.write_text(f"#!/bin/sh\necho unexpected >> {shlex.quote(str(trace))}\nexit 99\n")
    docker.chmod(0o755)
    env = {
        **os.environ,
        "HOME": str(home),
        "PATH": f"{local_bin}{os.pathsep}{os.environ['PATH']}",
        "CODEX_HOME": str(codex_home),
        "AGENT_CANON_NATIVE_BIN": str(native_cli_input),
        "AGENT_CANON_DOCKER": str(docker),
    }
    upstream = tmp_path / "upstream"
    subprocess.run(
        ["bash", "-c", 'source "$1"; prepare_external_skill_fixtures "$2"',
         "bash", str(ROOT / "tests/bootstrap/external_skills.sh"), str(upstream)],
        check=True,
    )
    env["GIT_CONFIG_GLOBAL"] = str(upstream / "gitconfig")
    common = [str(BOOTSTRAP), "--control-parent-root", str(home)]
    for operation in ["install", "status"]:
        result = subprocess.run([*common, operation], env=env, capture_output=True, text=True)
        assert result.returncode == 0, result.stderr
    skills = home / ".agents/skills"
    assert skills.resolve() == ROOT / ".codex/personal/skills"
    for source in (ROOT / ".codex/agents").glob("*.toml"):
        assert (home / ".codex/agents" / source.name).resolve() == source
    assert not trace.exists()
    assert not (home / ".runtime/container-state/tasks").exists()
    result = subprocess.run([*common, "uninstall"], env=env, capture_output=True, text=True)
    assert result.returncode == 0, result.stderr
    assert not skills.exists()
    assert not trace.exists()


@pytest.mark.parametrize("operation", ["start", "stop", "rollback", "gc", "task", "eval", "tool"])
def test_legacy_runtime_operations_preserve_old_state(tmp_path: Path, operation: str) -> None:
    runtime = tmp_path / ".runtime"
    legacy = runtime / "container-state/spool/preserved.txt"
    legacy.parent.mkdir(parents=True)
    legacy.write_bytes(b"synthetic old evidence")
    active = runtime / "host-state/active-image.tsv"
    active.parent.mkdir()
    active.write_bytes(b"synthetic old image state")
    trace = tmp_path / "docker-called"
    docker = tmp_path / "docker"
    docker.write_text(f"#!/bin/sh\ntouch {shlex.quote(str(trace))}\nexit 99\n")
    docker.chmod(0o700)
    result = subprocess.run(
        [str(BOOTSTRAP), "--control-parent-root", str(tmp_path), operation],
        env={**os.environ, "AGENT_CANON_DOCKER": str(docker)},
        capture_output=True, text=True,
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "unsupported_operation"
    assert not trace.exists()
    assert legacy.read_bytes() == b"synthetic old evidence"
    assert active.read_bytes() == b"synthetic old image state"
