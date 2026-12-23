"""The host lends exactly one project to a command."""

import subprocess
from pathlib import Path

import pytest

ADAPTER = Path(__file__).resolve().parents[2] / "bootstrap/host/lifecycle/entrypoint.sh"


@pytest.mark.parametrize("bad", ["", "/", ".", "..", "missing", "via-link", "a,b"])
def test_unsafe_root_rejected_before_mount(tmp_path: Path, bad: str) -> None:
    (tmp_path / "a,b").mkdir()
    (tmp_path / "project").mkdir()
    (tmp_path / "via-link").symlink_to(tmp_path / "project")
    result = subprocess.run(
        ["bash", "-c", 'source "$1"; AGENT_CANON_CONTROL_ROOT=$PWD; _agent_canon_request_root "$2"',
         "test", str(ADAPTER), bad],
        cwd=tmp_path, text=True, capture_output=True,
    )
    assert result.returncode != 0
    assert "target_root_invalid" in result.stderr


def test_current_directory_with_spaces(tmp_path: Path) -> None:
    project = tmp_path / "project with spaces"
    project.mkdir()
    result = subprocess.run(
        ["bash", "-c", """
source "$1"
AGENT_CANON_CONTROL_ROOT=$PWD
cd "$2"
_agent_canon_request_root "$(pwd -P)" || exit $?
printf "%s\\n" "$AGENT_CANON_TARGET_HOST_ROOT" "$AGENT_CANON_TARGET_CONTAINER_ROOT"
""", "test", str(ADAPTER), str(project)],
        cwd=tmp_path, text=True, capture_output=True, check=True,
    )
    source, destination = result.stdout.splitlines()
    assert source == str(project.resolve())
    assert destination.startswith("/targets/")


def test_git_metadata_failure_is_not_a_successful_empty_plan(tmp_path: Path) -> None:
    (tmp_path / ".git").write_text("gitdir: /does-not-exist\n")
    result = subprocess.run(
        [
            "bash",
            "-c",
            'source "$1"; AGENT_CANON_REPOSITORY_ROOT=$2; _agent_canon_git_mounts',
            "test",
            str(ADAPTER),
            str(tmp_path),
        ],
        capture_output=True,
        text=True,
    )
    assert result.returncode != 0
    assert result.stdout == ""


def test_linked_targets_share_native_read_only_git_mount(tmp_path: Path) -> None:
    """Two worktrees need one common Git bind, preserving their native HEAD files."""
    repository = tmp_path / "source"
    repository.mkdir()
    subprocess.run(["git", "init", str(repository)], check=True, capture_output=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(repository),
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "seed",
        ],
        check=True,
        capture_output=True,
    )
    first, second = tmp_path / "first", tmp_path / "second"
    for path in (first, second):
        subprocess.run(
            ["git", "-C", str(repository), "worktree", "add", "--detach", str(path)],
            check=True,
            capture_output=True,
        )
    result = subprocess.run(
        [
            "bash",
            "-c",
            'source "$1"; AGENT_CANON_REPOSITORY_ROOT=$2; _agent_canon_git_mounts "$3"',
            "test",
            str(ADAPTER),
            str(first),
            str(second),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    common = repository / ".git"
    assert result.stdout == f"{common}\t{common}\tfalse\n"


def test_rollback_metadata_allows_retired_checkout(tmp_path: Path) -> None:
    """Reading a GC plan needs identities, not a still-existing checkout mount."""
    missing = tmp_path / "deleted"
    plan = tmp_path / "rollback-plan.tsv"
    plan.write_text(
        "schema\tagent-canon.rollback-plan.v1\nimage-id\t"
        + "sha256:"
        + "a" * 64
        + "\nimage-ref\tagent-canon-tools:rollback\n"
        + f"mount\tmount\t{missing}\t/targets/old\ttrue\n",
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            'source "$1"; AGENT_CANON_STATE_ROOT=$2; _agent_canon_read_rollback_plan "$3"',
            "test",
            str(ADAPTER),
            str(tmp_path),
            str(tmp_path / "projection.tsv"),
        ],
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr
    assert not missing.exists()
    assert not (tmp_path / "projection.tsv").exists()


@pytest.mark.parametrize("security,expected", [
    ("name=seccomp,name=rootless", "0:0"),
    ("name=seccomp", "1234:4321"),
])
def test_bind_identity_uses_daemon_namespace(security: str, expected: str) -> None:
    result = subprocess.run(
        ["bash", "-c", """
source "$1"
docker_info() { echo "$fixture_security"; }
id() { if [[ "$1" == -u ]]; then echo 1234; else echo 4321; fi; }
fixture_security=$2
AGENT_CANON_DOCKER_CMD=docker_info
_agent_canon_caller_user
""", "test", str(ADAPTER), security],
        check=True, text=True, capture_output=True,
    )
    assert result.stdout == expected
