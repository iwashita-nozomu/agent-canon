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
ADAPTER = ROOT / "bootstrap" / "host" / "lifecycle" / "entrypoint.sh"


def test_shell_uninstall_removes_only_managed_skill_link(tmp_path: Path) -> None:
    """Uninstall removes one directory link, not sibling or system entries."""
    home = tmp_path / "home"
    repository = tmp_path / "repository"
    state = tmp_path / "state"
    source = repository / ".codex" / "personal" / "skills"
    foreign_source = tmp_path / "foreign-source"
    source.mkdir(parents=True)
    foreign_source.mkdir()
    (foreign_source / "SKILL.md").write_text("foreign\n", encoding="utf-8")
    (source / "empirical-prompt-tuning").mkdir(parents=True)
    (source / "empirical-prompt-tuning" / "SKILL.md").write_text(
        "canonical\n", encoding="utf-8"
    )
    managed_link = home / ".agents" / "skills"
    foreign_link = home / ".agents" / "foreign"
    managed_link.parent.mkdir(parents=True)
    managed_link.symlink_to(source, target_is_directory=True)
    foreign_link.symlink_to(foreign_source, target_is_directory=True)
    system_sentinel = home / ".codex" / "skills" / ".system" / "SKILL.md"
    system_sentinel.parent.mkdir(parents=True)
    system_sentinel.write_text("system\n", encoding="utf-8")
    state.mkdir()
    manifest = state / "global-links.tsv"
    manifest.write_text(
        f"schema\tagent-canon.global-links.v1\nlink\t{managed_link}\t{source}\n",
        encoding="utf-8",
    )
    script = f"""
source {str(ADAPTER)!r}
set +e
HOME={str(home)!r}
AGENT_CANON_CONTROL_ROOT={str(home)!r}
AGENT_CANON_STATE_ROOT={str(state)!r}
export HOME AGENT_CANON_CONTROL_ROOT AGENT_CANON_STATE_ROOT
_agent_canon_remove_global_links
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0, result.stderr
    assert not managed_link.exists() and not managed_link.is_symlink()
    assert (
        foreign_link.is_symlink() and foreign_link.resolve() == foreign_source.resolve()
    )
    assert system_sentinel.read_text(encoding="utf-8") == "system\n"


def test_shell_install_preserves_unowned_skill_directory(
    tmp_path: Path,
) -> None:
    """An unowned nonempty directory must not be deleted to install a link."""
    home = tmp_path / "home"
    repository = tmp_path / "repository"
    state = tmp_path / "state"
    runtime = tmp_path / "runtime"
    runtime.mkdir()
    source = repository / ".codex" / "personal" / "skills"
    agents = repository / ".codex" / "agents"
    source.mkdir(parents=True)
    agents.mkdir(parents=True)
    (source / "current" / "SKILL.md").parent.mkdir(parents=True)
    (source / "current" / "SKILL.md").write_text("current\n", encoding="utf-8")
    (agents / "worker.toml").write_text("name = 'worker'\n", encoding="utf-8")
    legacy = home / ".agents" / "skills"
    (legacy / "stale" / "SKILL.md").parent.mkdir(parents=True)
    (legacy / "stale" / "SKILL.md").write_text("stale\n", encoding="utf-8")
    state.mkdir(parents=True)
    script = f"""
source {str(ADAPTER)!r}
set -e
HOME={str(home)!r}
AGENT_CANON_CONTROL_ROOT={str(home)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_STATE_ROOT={str(state)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
export HOME AGENT_CANON_CONTROL_ROOT AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_STATE_ROOT AGENT_CANON_RUNTIME_ROOT
_agent_canon_apply_context_defaults() {{ :; }}
_agent_canon_install_global_links
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0
    assert "skill_link_collision" in result.stderr
    assert json.loads(result.stderr)["status"] == "warning"
    assert not legacy.is_symlink()
    assert (legacy / "stale/SKILL.md").read_text() == "stale\n"


def test_shell_install_preserves_foreign_codex_config_symlink(tmp_path: Path) -> None:
    """A foreign config symlink is typed and never dereferenced or replaced."""
    home = tmp_path / "home"
    repository = tmp_path / "repository"
    state = tmp_path / "state"
    runtime = tmp_path / "runtime"
    runtime.mkdir()
    foreign = tmp_path / "foreign-config.toml"
    source = repository / ".codex" / "personal" / "skills"
    source.mkdir(parents=True)
    (source / "current" / "SKILL.md").parent.mkdir(parents=True)
    (source / "current" / "SKILL.md").write_text("current\n", encoding="utf-8")
    foreign.write_text("model = 'foreign'\n", encoding="utf-8")
    config = home / ".codex" / "config.toml"
    config.parent.mkdir(parents=True)
    config.symlink_to(foreign)
    state.mkdir(parents=True)
    script = f"""
source {str(ADAPTER)!r}
set +e
HOME={str(home)!r}
AGENT_CANON_CONTROL_ROOT={str(home)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_STATE_ROOT={str(state)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
export HOME AGENT_CANON_CONTROL_ROOT AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_STATE_ROOT AGENT_CANON_RUNTIME_ROOT
_agent_canon_install_global_links
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0
    assert json.loads(result.stderr)["code"] == "config_link_collision"
    assert json.loads(result.stderr)["status"] == "warning"
    assert config.is_symlink() and config.resolve() == foreign.resolve()
    assert not (repository / ".codex" / "personal" / "config.toml").exists()


@pytest.mark.parametrize(
    "compatibility_args",
    (
        ("--remote", "origin", "--branch", "main"),
        ("--remote=legacy-remote", "--branch=feature"),
    ),
)
def test_sync_ignores_legacy_remote_and_branch_values(
    tmp_path: Path, compatibility_args: tuple[str, ...]
) -> None:
    """Legacy caller flags remain accepted while Git uses the fixed source target."""
    repository = tmp_path / "agent-canon"
    repository.mkdir()
    runtime = tmp_path / "runtime"
    fake_bin = tmp_path / "bin"
    fake_bin.mkdir()
    git_log = tmp_path / "git-argv"
    fake_git = fake_bin / "git"
    fake_git.write_text(
        """#!/usr/bin/env bash
set -eu
if [[ "${3:-}" == rev-parse ]]; then
  if [[ "${5:-}" == 'HEAD^{tree}' ]]; then
    printf '%s\\n' 2222222222222222222222222222222222222222
  else
    printf '%s\\n' 1111111111111111111111111111111111111111
  fi
elif [[ "${3:-}" == fetch || "${3:-}" == checkout ]]; then
  printf '%s\\n' "${@:3}" >> "$GIT_LOG"
else
  printf 'unexpected git argv: %s\\n' "$*" >&2
  exit 1
fi
""",
        encoding="utf-8",
    )
    fake_git.chmod(0o755)
    fake_docker = fake_bin / "docker"
    fake_docker.write_text(
        """#!/usr/bin/env bash
set -eu
if [[ "$1:$2" == image:inspect ]]; then
  printf '%s\\n' sha256:fake-image
else
  printf 'unexpected docker argv: %s\\n' "$*" >&2
  exit 1
fi
""",
        encoding="utf-8",
    )
    fake_docker.chmod(0o755)
    archive_cli = repository / "tools/bin/agent-canon"
    archive_cli.parent.mkdir(parents=True)
    archive_cli.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    archive_cli.chmod(0o755)
    shell_args = " ".join(repr(argument) for argument in compatibility_args)
    script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_DOCKER={str(fake_docker)!r}
PATH={str(fake_bin)!r}:$PATH
GIT_LOG={str(git_log)!r}
AGENT_CANON_NATIVE_BIN={str(archive_cli)!r}
export AGENT_CANON_DOCKER PATH GIT_LOG AGENT_CANON_NATIVE_BIN
_agent_canon_validate_roots() {{
  AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
  AGENT_CANON_PRIVATE_LOG_ROOT={str(tmp_path / "private-log")!r}
  export AGENT_CANON_RUNTIME_ROOT
  export AGENT_CANON_PRIVATE_LOG_ROOT
}}
_agent_canon_scheduler_locked() {{ return 0; }}
bootstrap_host_entrypoint {str(repository)!r} --control-parent-root {str(tmp_path)!r} \
  sync --install-root {str(repository)!r} {shell_args}
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0, result.stderr
    assert git_log.read_text(encoding="utf-8").splitlines() == [
        "fetch",
        "origin",
        "main",
        "checkout",
        "--force",
        "-B",
        "main",
        "FETCH_HEAD",
    ]


def test_source_sync_state_writer_uses_nested_directory(tmp_path: Path) -> None:
    """Atomic state writes target the canonical directory and preserve old records."""
    runtime = tmp_path / "runtime"
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
_agent_canon_source_sync_write failed old_failure /source \\
  0123456789012345678901234567890123456789 \\
  abcdefabcdefabcdefabcdefabcdefabcdefabcd origin unknown main \\
  2026-08-27T00:00:00Z old_failure
before=$(< {str(runtime / "source-sync/source-sync.json")!r})
AGENT_CANON_TEST_INTERRUPT_STATE_WRITE=1 _agent_canon_source_sync_write success updated /source \\
  1111111111111111111111111111111111111111 \\
  2222222222222222222222222222222222222222 origin unknown main \\
  2026-08-27T00:00:01Z
interrupted_rc=$?
test "$interrupted_rc" -eq 99
test "$before" = "$(< {str(runtime / "source-sync/source-sync.json")!r})"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 0, completed.stderr
    source_sync = runtime / "source-sync"
    assert source_sync.stat().st_mode & 0o777 == 0o755
    assert (source_sync / "source-sync.json").stat().st_mode & 0o777 == 0o644


@pytest.mark.parametrize("operation", ["install", "update", "status", "sync"])
def test_operation_help_has_no_path_or_docker_side_effects(
    tmp_path: Path, operation: str
) -> None:
    """Operation help exits before validating or preparing any host state."""
    control = tmp_path / "missing-control"
    docker = tmp_path / "docker-counter"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        f"printf '%s\\n' called >> {tmp_path / 'docker.calls'}\n"
        "exit 99\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    completed = subprocess.run(
        [
            str(BOOTSTRAP),
            "--repository-root",
            str(tmp_path / "missing-repository"),
            "--control-parent-root",
            str(control),
            operation,
            "--help",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "AGENT_CANON_DOCKER": str(docker)},
    )
    assert completed.returncode == 0, completed.stderr
    assert f"bootstrap.sh {operation}" in completed.stdout
    assert not control.exists()
    assert not (tmp_path / "docker.calls").exists()


def test_symlinked_control_runtime_is_rejected_before_runtime_creation(
    tmp_path: Path,
) -> None:
    """A symlinked control runtime is rejected before any runtime write."""
    repository = tmp_path / "agent-canon"
    control = tmp_path / "control"
    outside = tmp_path / "outside-runtime"
    repository.mkdir()
    control.mkdir()
    outside.mkdir()
    (outside / "sentinel").write_text("untouched\n", encoding="utf-8")
    (control / ".runtime").symlink_to(outside, target_is_directory=True)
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
    assert (control / ".runtime").is_symlink()
    assert not (repository / ".runtime").exists()
    assert not (outside / "container-state").exists()
    assert not (tmp_path / "agent-canon-log").exists()


def test_symlinked_private_log_is_rejected_before_runtime_creation(
    tmp_path: Path,
) -> None:
    """A symlinked install sibling cannot redirect private log writes."""
    repository = tmp_path / "agent-canon"
    control = tmp_path / "control"
    outside = tmp_path / "outside-log"
    repository.mkdir()
    control.mkdir()
    outside.mkdir()
    (outside / "sentinel").write_text("untouched\n", encoding="utf-8")
    (tmp_path / "agent-canon-log").symlink_to(outside, target_is_directory=True)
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
    assert not (repository / ".runtime").exists()


def test_scheduler_template_invokes_shell_bootstrap() -> None:
    """Generated systemd units keep the shell boundary as their entrypoint."""
    text = (
        ROOT / "bootstrap/host/scheduler/systemd/user/agent-canon-sync.service.in"
    ).read_text(encoding="utf-8")
    assert "ExecStart=@BOOTSTRAP@" in text
    assert "sync" in next(line for line in text.splitlines() if line.startswith("ExecStart=")).split()
    assert "python3" not in text


def test_distribution_install_uninstall_without_docker(tmp_path: Path, native_cli_input: Path) -> None:
    home = tmp_path / "home"
    local_bin = home / ".local/bin"
    local_bin.mkdir(parents=True)
    # Avoid optional RTK setup network activity in this distribution test.
    rtk = local_bin / "rtk"
    rtk.write_text("#!/bin/sh\nexit 0\n")
    rtk.chmod(0o755)
    codex_home = tmp_path / "other-codex"
    codex_home.mkdir()
    trace = tmp_path / "docker.calls"
    docker = tmp_path / "docker"
    docker.write_text(f"#!/bin/sh\necho unexpected >> {shlex.quote(str(trace))}\nexit 99\n")
    docker.chmod(0o755)
    env = {
        **os.environ,
        "HOME": str(home),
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
