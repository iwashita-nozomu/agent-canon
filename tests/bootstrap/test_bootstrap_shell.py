"""Checks for the host-only bootstrap adapter boundary."""

from __future__ import annotations

import hashlib
import json
import os
import shlex
import shutil
import subprocess
import time
from pathlib import Path

import pytest

from conftest import create_source_checkout

ROOT = Path(__file__).resolve().parents[2]
BOOTSTRAP = ROOT / "bootstrap.sh"
ADAPTER = ROOT / "bootstrap" / "host" / "lifecycle" / "entrypoint.sh"
GPU006_FIXTURE = (
    ROOT / "tests" / "fixtures" / "bootstrap" / "gpu006_stale_source_sync_resident.json"
)


def test_host_entrypoint_has_no_python_fallback() -> None:
    """A minimal host can reach Docker without importing AgentCanon Python."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "bootstrap_python_entrypoint" not in text
    assert "exec python3" not in text
    assert '"$AGENT_CANON_DOCKER_CMD" exec' in text
    assert "--container-control" not in text
    assert "docker.sock" not in text
    assert "AGENT_CANON_CONTAINER_NETWORK" in text
    assert "docker-rpc" not in text
    controller = (
        ROOT / "tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs"
    ).read_text(encoding="utf-8")
    assert "AGENT_CANON_DOCKER_RPC" not in controller


def test_retired_pretooluse_hook_returns_before_runtime_setup(tmp_path: Path) -> None:
    result = subprocess.run(
        [
            str(BOOTSTRAP),
            "--control-parent-root",
            str(tmp_path / "missing"),
            "codex",
            "hook",
            "PreToolUse",
        ],
        input='{"tool_name":"Bash","tool_input":{"command":"git worktree add -b topic path"}}',
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "AGENT_CANON_DOCKER": str(tmp_path / "missing-docker")},
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout == ""
    assert result.stderr == ""
    assert not (tmp_path / "missing").exists()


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


@pytest.mark.parametrize(
    "resident", ["absent", "stopped", "docker-unavailable", "unowned"]
)
def test_source_hook_keeps_host_prompt_check_when_resident_is_unavailable(
    tmp_path: Path, native_cli_input: Path, resident: str
) -> None:
    control = tmp_path / "control"
    control.mkdir()
    fake_state = tmp_path / "docker-state.json"
    calls = tmp_path / "docker-calls.tsv"
    docker = ROOT / "tests/bootstrap/fake_docker.py"
    if resident == "docker-unavailable":
        docker = tmp_path / "missing-docker"
    if resident in {"stopped", "unowned"}:
        digest = hashlib.sha256(str(control.resolve()).encode()).hexdigest()
        fake_state.write_text(
            json.dumps(
                {
                    "images": {},
                    "containers": {
                        f"agent-canon-tools-{digest[:16]}": {
                            "Id": "resident-id",
                            "State": {"Running": resident == "unowned"},
                        }
                    },
                }
            ),
            encoding="utf-8",
        )
    if resident == "unowned":
        active_image = control / ".runtime/host-state/active-image.tsv"
        active_image.parent.mkdir(parents=True)
        active_image.write_text(
            "schema\tagent-canon.active-image.v1\n"
            "image-ref\tfixture:latest\n"
            f"image-id\tsha256:{'a' * 64}\n",
            encoding="utf-8",
        )
    env = {
        **os.environ,
        "HOME": str(control),
        "AGENT_CANON_DOCKER": str(docker),
        "AGENT_CANON_NATIVE_BIN": str(native_cli_input),
        "FAKE_DOCKER_STATE": str(fake_state),
        "FAKE_DOCKER_CALLS": str(calls),
    }
    command = [str(BOOTSTRAP), "--control-parent-root", str(control), "codex", "hook"]
    secret = "sk-abcdefghijklmnopqrstuvwxyz1234567890"
    for event, prompt, blocked in (
        ("UserPromptSubmit", "a harmless fixture prompt", False),
        ("UserPromptSubmit", f"use {secret}", True),
        ("PostToolUse", "", False),
    ):
        result = subprocess.run(
            [*command, event],
            input=json.dumps({"hook_event_name": event, "prompt": prompt}),
            check=False,
            capture_output=True,
            text=True,
            env=env,
            timeout=15,
        )
        assert result.returncode == 0, result.stderr
        warning = json.loads(result.stderr.splitlines()[-1])
        assert warning["status"] == "warning"
        assert warning["code"] == "runtime_unavailable"
        if resident == "unowned":
            assert '"code":"container_ownership_mismatch"' in result.stderr
        if blocked:
            assert json.loads(result.stdout)["decision"] == "block"
            assert secret not in result.stdout
        else:
            assert result.stdout == ""
    if calls.is_file():
        assert all(
            call.startswith("container\tinspect\t")
            for call in calls.read_text(encoding="utf-8").splitlines()
        )
    assert not (control / ".runtime/spool").exists()


def test_codex_hook_routes_register_only_trusted_project_targets(
    tmp_path: Path,
    native_cli_input: Path,
    controller_test_driver: Path,
) -> None:
    """Both hook routes reuse the resident and target API with exact file cleanup."""
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "agent-canon"
    source_worktree = tmp_path / "agent-canon-worktree"
    bundle = control / ".runtime" / "codex-plugin"
    codex_home = tmp_path / "codex-home"
    trusted = tmp_path / "trusted-project"
    untrusted = tmp_path / "untrusted-project"
    for path in (home, control, trusted, untrusted):
        path.mkdir()
    create_source_checkout(repository)
    subprocess.run(
        ["git", "-C", str(repository), "update-ref", "refs/heads/main", "HEAD"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "set-url", "origin", str(repository)],
        check=True,
    )
    runtime_root = control / ".runtime"
    native_binary = native_cli_input
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    state_path = tmp_path / "docker-state.json"
    calls_path = tmp_path / "docker-calls.tsv"
    environment = {
        **os.environ,
        "HOME": str(home),
        "CODEX_HOME": str(codex_home),
        "AGENT_CANON_CONTROL_PARENT_ROOT": str(control),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(state_path),
        "FAKE_DOCKER_CALLS": str(calls_path),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
        "FAKE_DOCKER_NATIVE_BIN": str(native_binary),
        "FAKE_DOCKER_CONTROLLER_TEST_DRIVER": str(controller_test_driver),
        "AGENT_CANON_RUNTIME_ROOT": str(control / ".runtime"),
    }
    source_common = [
        str(repository / "bootstrap.sh"),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
    ]

    installed = subprocess.run(
        [*source_common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert installed.returncode == 0, installed.stderr
    subprocess.run(
        [
            "git",
            "-C",
            str(repository),
            "worktree",
            "add",
            "--detach",
            str(source_worktree),
            "HEAD",
        ],
        check=True,
        capture_output=True,
        text=True,
    )

    trusted_config = (
        f"[projects.{json.dumps(str(source_worktree))}]\n"
        'trust_level = "trusted"\n'
        f"[projects.{json.dumps(str(trusted))}]\n"
        'trust_level = "trusted"\n'
        f"[projects.{json.dumps(str(untrusted))}]\n"
        'trust_level = "untrusted"\n'
    )
    codex_config = codex_home / "config.toml"
    codex_config.parent.mkdir(parents=True, exist_ok=True)
    codex_config.write_text(trusted_config, encoding="utf-8")
    config_before = codex_config.read_bytes()

    source_hooks = json.loads(
        (source_worktree / ".codex/hooks.json").read_text(encoding="utf-8")
    )
    source_command = source_hooks["hooks"]["UserPromptSubmit"][0]["hooks"][0]["command"]
    source_roots = (repository, source_worktree)
    source_bytecode_before = {
        (str(root), path.relative_to(root).as_posix())
        for root in source_roots
        for path in root.rglob("__pycache__")
    }
    source_hook = subprocess.run(
        ["bash", "-c", source_command],
        cwd=source_worktree / "tests",
        input=json.dumps(
            {
                "hook_event_name": "UserPromptSubmit",
                "cwd": str(source_worktree),
                "prompt": "a harmless fixture prompt",
            }
        ),
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert source_hook.returncode == 0, source_hook.stderr
    assert source_hook.stdout == ""
    assert source_hook.stderr == ""
    calls = calls_path.read_text(encoding="utf-8").splitlines()
    assert any(
        "\tcodex\thook-admission\t--event\tUserPromptSubmit" in call for call in calls
    )
    assert any("agent-canon\tcodex-hook\tUserPromptSubmit" in call for call in calls)
    assert not any("\tcodex\thook\t--event\t" in call for call in calls)
    assert codex_config.read_bytes() == config_before
    mounts = control / ".runtime" / "container-state" / "mounts.tsv"
    assert {
        line.split("\t")[2] for line in mounts.read_text(encoding="utf-8").splitlines()
    } == {str(source_worktree.resolve())}
    source_bytecode_after = {
        (str(root), path.relative_to(root).as_posix())
        for root in source_roots
        for path in root.rglob("__pycache__")
    }
    assert source_bytecode_after == source_bytecode_before
    assert not list(runtime_root.glob(".bootstrap.stdout.*"))
    assert not list(runtime_root.glob(".bootstrap.stderr.*"))
    assert not list(runtime_root.glob(".manifest-projection.*"))
    source_target_removed = subprocess.run(
        [
            str(source_worktree / "bootstrap.sh"),
            "--control-parent-root",
            str(control),
            "target",
            "remove",
            "--root",
            str(source_worktree),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert source_target_removed.returncode == 0, source_target_removed.stderr
    assert mounts.read_text(encoding="utf-8") == ""
    assert not list(runtime_root.glob(".bootstrap.stdout.*"))
    assert not list(runtime_root.glob(".bootstrap.stderr.*"))

    exported = subprocess.run(
        [
            str(native_binary),
            "template-bundle",
            "export",
            "--source-root",
            str(repository),
            "--source-ref",
            "HEAD",
            "--profile",
            "codex-user",
            "--output",
            str(bundle),
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert exported.returncode == 0, exported.stderr

    bundle_common = [
        str(bundle / "bootstrap.sh"),
        "--control-parent-root",
        str(control),
    ]
    bundle_manifest = bundle / "codex-user-bundle.json"
    bundle_digest_before_collision = hashlib.sha256(
        bundle_manifest.read_bytes()
    ).hexdigest()
    bundle_agents = bundle / "AGENTS.md"
    bundle_agents_before_collision = (
        bundle_agents.read_bytes() if bundle_agents.exists() else None
    )
    for invalid_codex_home in (bundle, bundle / "nested-codex-home"):
        collision = subprocess.run(
            [*bundle_common, "codex", "bundle-install"],
            check=False,
            capture_output=True,
            text=True,
            env={**environment, "CODEX_HOME": str(invalid_codex_home)},
            timeout=120,
        )
        assert collision.returncode == 2
        assert "codex_install_path_invalid" in collision.stderr
        assert (
            bundle_agents.read_bytes() if bundle_agents.exists() else None
        ) == bundle_agents_before_collision
        if invalid_codex_home != bundle:
            assert not invalid_codex_home.exists()
        assert not list(runtime_root.glob(".bootstrap.stdout.*"))
        assert not list(runtime_root.glob(".bootstrap.stderr.*"))
        assert not list(runtime_root.glob(".codex-bundle-install.*"))
        assert hashlib.sha256(bundle_manifest.read_bytes()).hexdigest() == (
            bundle_digest_before_collision
        )

    global_links = control / ".runtime" / "container-state" / "global-links.tsv"
    link_record = (
        f"link\t{home / '.agents/skills'}\t{repository / '.codex/personal/skills'}\n"
    )
    config_record = (
        f"config\t{codex_home / 'config.toml'}\t"
        f"{repository / '.codex/personal/config.toml'}\t600\t{'a' * 64}\n"
    )
    global_links.write_text(
        "schema\tagent-canon.global-links.v1\n" + link_record + config_record,
        encoding="utf-8",
    )
    bundle_install = subprocess.run(
        [*bundle_common, "codex", "bundle-install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert bundle_install.returncode == 0, bundle_install.stderr
    install_receipt = json.loads(bundle_install.stdout)
    assert install_receipt["operation"] == "codex_bundle_install"
    assert install_receipt["files"] > 1
    assert not list(runtime_root.glob(".codex-bundle-install.*"))
    assert not list(runtime_root.glob(".bundle-files.*"))
    assert not list(runtime_root.glob(".global-links.*"))
    assert not list(codex_home.rglob(".agent-canon-bundle-install.*"))
    assert not list(codex_home.rglob(".agent-canon-bundle-backup.*"))
    manifest_lines = global_links.read_text(encoding="utf-8").splitlines()
    assert link_record.rstrip("\n") in manifest_lines
    assert config_record.rstrip("\n") in manifest_lines
    installed_guidance = codex_home / "AGENTS.md"
    installed_agent = codex_home / "agents" / "agent-canon-worker.toml"
    assert installed_guidance.is_symlink()
    assert installed_agent.is_symlink()
    assert (
        installed_guidance.read_bytes() == (bundle / "guidance/AGENTS.md").read_bytes()
    )
    assert (
        installed_agent.read_bytes()
        == (bundle / "agents/agent-canon-worker.toml").read_bytes()
    )

    repeated_install = subprocess.run(
        [*bundle_common, "codex", "bundle-install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert repeated_install.returncode == 0, repeated_install.stderr
    assert global_links.read_text(encoding="utf-8").splitlines() == manifest_lines

    def run_hook(project: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [*bundle_common, "codex", "hook", "UserPromptSubmit"],
            input=json.dumps(
                {
                    "hook_event_name": "UserPromptSubmit",
                    "cwd": str(project),
                    "prompt": "a harmless fixture prompt",
                }
            ),
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )

    first_hook = run_hook(trusted)
    assert first_hook.returncode == 0, first_hook.stderr
    mounts = control / ".runtime" / "container-state" / "mounts.tsv"
    project_digest = hashlib.sha256(str(trusted.resolve()).encode("utf-8")).hexdigest()
    package_digest = hashlib.sha256(str(bundle.resolve()).encode("utf-8")).hexdigest()
    assert {line.split("\t")[1] for line in mounts.read_text().splitlines()} == {
        package_digest,
        project_digest,
    }

    repeated_hook = run_hook(trusted)
    assert repeated_hook.returncode == 0, repeated_hook.stderr
    assert {line.split("\t")[1] for line in mounts.read_text().splitlines()} == {
        package_digest,
        project_digest,
    }

    untrusted_hook = run_hook(untrusted)
    assert untrusted_hook.returncode == 0, untrusted_hook.stderr
    mounted_sources = {
        line.split("\t")[2] for line in mounts.read_text(encoding="utf-8").splitlines()
    }
    assert str(untrusted.resolve()) not in mounted_sources
    assert str(trusted.resolve()) in mounted_sources
    assert codex_config.read_bytes() == config_before

    removed_project = subprocess.run(
        [
            *bundle_common,
            "target",
            "remove",
            "--root",
            str(trusted),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert removed_project.returncode == 0, removed_project.stderr
    assert str(trusted.resolve()) not in {
        line.split("\t")[2] for line in mounts.read_text(encoding="utf-8").splitlines()
    }

    installed_guidance.unlink()
    installed_guidance.write_text("user-owned file\n", encoding="utf-8")
    collision = subprocess.run(
        [*bundle_common, "codex", "bundle-install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert collision.returncode == 0
    assert "codex_install_collision" in collision.stderr
    assert installed_guidance.read_text(encoding="utf-8") == "user-owned file\n"
    removed_bundle = subprocess.run(
        [*bundle_common, "codex", "bundle-uninstall"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert removed_bundle.returncode == 0, removed_bundle.stderr
    assert installed_guidance.read_text(encoding="utf-8") == "user-owned file\n"
    assert not installed_agent.exists()
    assert not list(runtime_root.glob(".global-links-validate.*"))
    assert not list(runtime_root.glob(".global-links-remove.*"))
    assert not any(
        line.startswith("bundle-file\t")
        for line in global_links.read_text(encoding="utf-8").splitlines()
    )
    final_manifest_lines = global_links.read_text(encoding="utf-8").splitlines()
    assert link_record.rstrip("\n") in final_manifest_lines
    assert config_record.rstrip("\n") in final_manifest_lines
    assert not any(
        line.split("\t")[2] == str(bundle.resolve())
        for line in mounts.read_text(encoding="utf-8").splitlines()
    )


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


def test_install_cleanup_warns_and_preserves_a_symlink(tmp_path: Path) -> None:
    runtime = tmp_path / "runtime"
    state = runtime / "container-state"
    state.mkdir(parents=True)
    foreign = tmp_path / "keep.txt"
    foreign.write_text("keep\n", encoding="utf-8")
    plan = state / "rollback-plan.tsv"
    plan.symlink_to(foreign)
    result = subprocess.run(
        [
            "bash",
            "-c",
            f"source {str(ADAPTER)!r}\n"
            f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}\n"
            f"AGENT_CANON_STATE_ROOT={str(state)!r}\n"
            "_agent_canon_reset_install_projection\n",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    assert json.loads(result.stderr)["code"] == "install_cleanup_pending"
    assert plan.is_symlink()
    assert foreign.read_text(encoding="utf-8") == "keep\n"


def test_shell_install_applies_only_canonical_context_defaults(tmp_path: Path) -> None:
    """Managed global config passes its TOML through the resident writer."""
    home = tmp_path / "home"
    repository = tmp_path / "repository"
    state = tmp_path / "state"
    runtime = tmp_path / "runtime"
    runtime.mkdir()
    source = repository / ".codex" / "personal" / "skills"
    source.mkdir(parents=True)
    (source / "current" / "SKILL.md").parent.mkdir(parents=True)
    (source / "current" / "SKILL.md").write_text("current\n", encoding="utf-8")
    project_config = repository / ".codex" / "config.toml"
    project_config.parent.mkdir(parents=True, exist_ok=True)
    project_config.write_text(
        "model_context_window = 1050000\n"
        "model_auto_compact_token_limit = 900000\n"
        "[agents]\nmax_threads = 3\n",
        encoding="utf-8",
    )
    global_config = home / ".codex" / "config.toml"
    global_config.parent.mkdir(parents=True)
    global_config.write_text(
        "model_context_window = 1000000\n"
        'approval_policy = "on-request"\n'
        "[agents]\nmax_threads = 8\n",
        encoding="utf-8",
    )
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
_agent_canon_container_exec() {{
  [[ "$1" == candidate ]] || return 90
  shift
  [[ "$1" == --stdin ]] || return 91
  shift
  [[ "$1" == agent-canon &&
     "$2" == codex-config && "$3" == --source-config &&
     "$4" == "$AGENT_CANON_SOURCE_DESTINATION/.codex/config.toml" ]] || return 92
  local personal
  personal=$(cat) || return 93
  [[ "$personal" == *approval_policy* ]] || return 94
  printf '%s\n' \
    'model_context_window = 1050000' \
    'model_auto_compact_token_limit = 900000' \
    'approval_policy = "on-request"' \
    '[agents]' \
    'max_threads = 8'
}}
_agent_canon_install_global_links candidate
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 0, result.stderr
    assert global_config.is_symlink()
    personal_config = repository / ".codex" / "personal" / "config.toml"
    assert global_config.resolve() == personal_config.resolve()
    assert personal_config.read_text(encoding="utf-8") == (
        "model_context_window = 1050000\n"
        "model_auto_compact_token_limit = 900000\n"
        'approval_policy = "on-request"\n'
        "[agents]\nmax_threads = 8\n"
    )
    personal_config.write_text('approval_policy = "on-request"\n', encoding="utf-8")
    script_failure = f"""
source {str(ADAPTER)!r}
set +e
HOME={str(home)!r}
AGENT_CANON_CONTROL_ROOT={str(home)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_STATE_ROOT={str(state)!r}
AGENT_CANON_TEST_CONFIG_FAIL=1
export HOME AGENT_CANON_CONTROL_ROOT AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_STATE_ROOT
export AGENT_CANON_TEST_CONFIG_FAIL
_agent_canon_container_exec() {{ cat >/dev/null; return 2; }}
_agent_canon_apply_context_defaults candidate {str(personal_config)!r}
printf 'rc=%s\\n' "$?"
"""
    failure = subprocess.run(
        ["bash", "-c", script_failure], check=False, capture_output=True, text=True
    )
    assert failure.returncode == 0, failure.stderr
    assert failure.stdout.strip() == "rc=2"
    assert (
        personal_config.read_text(encoding="utf-8")
        == 'approval_policy = "on-request"\n'
    )
    assert not list(personal_config.parent.glob(".config.toml.context.*"))


def test_update_transaction_has_candidate_restore_path() -> None:
    """Host update retains the previous image until candidate finalization."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "old_image_id" in text
    assert "candidate_image_id" in text
    assert "_agent_canon_restore_candidate_failure" in text
    assert "AGENT_CANON_RESTORE_IMAGE_ID" in text
    assert 'image rm "$candidate_image_id"' in text
    assert "previous-image-id" in text
    assert "rollback-plan.tsv" in text
    assert "AGENT_CANON_ROLLBACK_IMAGE_ID" in text
    assert "image inspect" in text
    assert "container inspect" in text


def test_update_replacement_uses_one_host_owned_lock_without_bypass() -> None:
    """The host teardown-to-publication window has one non-bypassable lock."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "replacement.lock" in text
    assert "_agent_canon_replace_resident" in text
    assert 'flock -x "$lock_fd"' in text
    assert 'flock -u "$lock_fd"' in text
    assert "AGENT_CANON_LOCK_HELD" not in text
    assert "AGENT_CANON_LOCK_TOKEN" not in text
    assert "AGENT_CANON_LOCK_PID" not in text


def _run_forced_update_probe(
    tmp_path: Path,
    *,
    build_result: str,
    tag_result: str = "0",
    existing_plan: str = "",
    force_build: str | None = "1",
) -> tuple[subprocess.CompletedProcess[str], Path, Path, str, str]:
    """Exercise the forced-update ordering with a Docker-only fake."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    (runtime / "host-state").mkdir(parents=True)
    state_root.mkdir()
    control = tmp_path / "control"
    control.mkdir()
    private_log = tmp_path / "agent-canon-log"
    private_log.mkdir()
    (state_root / "mounts.tsv").write_text("", encoding="utf-8")
    (state_root / "mounts.toml").write_text("", encoding="utf-8")
    (runtime / "source-sync" / "source-sync.json").parent.mkdir(
        parents=True, exist_ok=True
    )
    (runtime / "source-sync" / "source-sync.json").write_text("{}\n", encoding="utf-8")
    old_ref = "agent-canon-tools:active"
    old_id = "sha256:" + "0" * 64
    (runtime / "host-state" / "active-image.tsv").write_text(
        f"schema\tagent-canon.active-image.v1\nimage-ref\t{old_ref}\nimage-id\t{old_id}\n",
        encoding="utf-8",
    )
    if existing_plan:
        (state_root / "rollback-plan.tsv").write_text(existing_plan, encoding="utf-8")
    marker = tmp_path / "retained"
    calls = tmp_path / "docker.calls"
    replaced = tmp_path / "replaced"
    candidate_id = "sha256:" + "1" * 64
    source_head = subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(calls)!r}\n"
        'if [[ "$1:$2" == image:inspect ]]; then\n'
        '  format="${4:-}"\n'
        f'  [[ {force_build!r} != 1 || -n "$format" ]] || exit 1\n'
        "  if [[ \"$format\" == *'.Os'* ]]; then printf '%s\\n' linux; exit 0; fi\n"
        "  if [[ \"$format\" == *'.Architecture'* ]]; then printf '%s\\n' amd64; exit 0; fi\n"
        f"  if [[ \"$format\" == *'org.opencontainers.image.revision'* ]]; then printf '%s\\n' {source_head!r}; exit 0; fi\n"
        "  if [[ \"$format\" == *'.RepoDigests'* ]]; then printf '%s\\n' ghcr.io/iwashita-nozomu/agent-canon@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa; exit 0; fi\n"
        '  ref="${@: -1}"\n'
        '  if [[ "$ref" == *rollback-* ]]; then\n'
        f"    [[ -f {str(marker)!r} ]] || exit 1\n    printf '%s\\n' {old_id!r}\n"
        "  else\n"
        f"    printf '%s\\n' {candidate_id!r}\n"
        "  fi\n"
        "  exit 0\n"
        "fi\n"
        'if [[ "$1" == tag ]]; then\n'
        f"  touch {str(marker)!r}\n  exit {tag_result}\n"
        "fi\n"
        'if [[ "$1" == pull ]]; then\n  exit 0\nfi\n'
        'if [[ "$1" == build ]]; then\n'
        f"  [[ -f {str(marker)!r} ]] || exit 91\n"
        f"  exit {build_result}\n"
        "fi\n"
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(private_log)!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
AGENT_CANON_ALLOW_BUILD=1
{f"AGENT_CANON_LOCAL_BUILD={force_build}" if force_build is not None else ""}
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_STATE_ROOT AGENT_CANON_PRIVATE_LOG_ROOT
export AGENT_CANON_DOCKER_CMD AGENT_CANON_ALLOW_BUILD
{"export AGENT_CANON_LOCAL_BUILD" if force_build is not None else ""}
_agent_canon_replace_resident_locked() {{
  printf '%s\\n' replaced > {str(replaced)!r}
  _agent_canon_commit_pending_rollback_plan
}}
_agent_canon_update_locked ''
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    return completed, calls, marker, old_id, candidate_id


def test_same_source_update_reuses_existing_environment_image(tmp_path: Path) -> None:
    """A default update reuses an existing environment image without I/O."""
    completed, calls, _marker, _old_id, _candidate_id = _run_forced_update_probe(
        tmp_path, build_result="0", force_build=None
    )
    assert completed.returncode == 0, completed.stderr
    operations = calls.read_text(encoding="utf-8").splitlines()
    assert any(operation.startswith("image inspect ") for operation in operations)
    assert not any(operation.startswith("pull ") for operation in operations)
    assert not any(operation.startswith("build ") for operation in operations)


def test_explicit_local_build_rebuilds_same_source_image(tmp_path: Path) -> None:
    """An explicit local-build request enters the candidate build path only."""
    completed, calls, _marker, _old_id, _candidate_id = _run_forced_update_probe(
        tmp_path, build_result="0", force_build="1"
    )
    assert completed.returncode == 0, completed.stderr
    assert (
        sum(
            operation.startswith("build ")
            for operation in calls.read_text(encoding="utf-8").splitlines()
        )
        == 1
    )
    assert not any(
        operation.startswith("pull ")
        for operation in calls.read_text(encoding="utf-8").splitlines()
    )


def test_local_build_retains_same_reference_before_build(tmp_path: Path) -> None:
    """The active immutable ID is tagged before an explicit local build."""
    completed, calls, marker, old_id, _candidate_id = _run_forced_update_probe(
        tmp_path, build_result="0"
    )
    assert completed.returncode == 0, completed.stderr
    operations = calls.read_text(encoding="utf-8").splitlines()
    assert next(
        index
        for index, operation in enumerate(operations)
        if operation.startswith("tag " + old_id)
    ) < operations.index(
        next(operation for operation in operations if operation.startswith("build "))
    )
    assert marker.is_file()
    assert (tmp_path / "runtime" / "container-state" / "rollback-plan.tsv").is_file()
    assert "rollback_plan_invalid" not in completed.stderr


def test_local_build_failure_preserves_previous_plan_and_active_image(
    tmp_path: Path,
) -> None:
    """A candidate build failure leaves the old resident metadata untouched."""
    previous_plan = "schema\tagent-canon.rollback-plan.v1\nimage-id\tsha256:previous\n"
    completed, calls, _marker, old_id, _candidate_id = _run_forced_update_probe(
        tmp_path, build_result="91", existing_plan=previous_plan
    )
    assert completed.returncode == 2
    assert '"code":"candidate_image_build_failed"' in completed.stderr
    assert not (tmp_path / "replaced").exists()
    assert (
        (tmp_path / "runtime" / "host-state" / "active-image.tsv")
        .read_text(encoding="utf-8")
        .endswith(f"image-id\t{old_id}\n")
    )
    assert (tmp_path / "runtime" / "container-state" / "rollback-plan.tsv").read_text(
        encoding="utf-8"
    ) == previous_plan
    assert not (
        tmp_path / "runtime" / "container-state" / ".pending-rollback-plan.tsv"
    ).exists()
    assert any(
        operation.startswith("build ")
        for operation in calls.read_text(encoding="utf-8").splitlines()
    )


def test_forced_retention_failure_stops_before_build(tmp_path: Path) -> None:
    """A failed retention tag is terminal and cannot enter candidate build."""
    completed, calls, _marker, _old_id, _candidate_id = _run_forced_update_probe(
        tmp_path, build_result="0", tag_result="91"
    )
    assert completed.returncode == 2
    assert '"code":"rollback_plan_invalid"' in completed.stderr
    assert not any(
        operation.startswith("build ")
        for operation in calls.read_text(encoding="utf-8").splitlines()
    )
    assert not (
        tmp_path / "runtime" / "container-state" / ".pending-rollback-plan.tsv"
    ).exists()


@pytest.mark.parametrize(
    ("failure_hook", "failure_rc"),
    [
        ("classify", 17),
        ("prune", 18),
        ("validate", 19),
        ("require", 20),
    ],
)
def test_replacement_failure_hooks_abort_before_teardown_or_state_callbacks(
    tmp_path: Path, failure_hook: str, failure_rc: int
) -> None:
    """Each post-lock ownership/mount gate stops the transaction immediately."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    (runtime / "host-state").mkdir(parents=True)
    state_root.mkdir()
    control = tmp_path / "control"
    control.mkdir()
    calls = tmp_path / "docker.calls"
    callbacks = tmp_path / "callbacks"
    docker = tmp_path / "docker"
    candidate_id = "sha256:" + "1" * 64
    old_id = "sha256:" + "0" * 64
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(calls)!r}\n"
        'if [[ "$1:$2" == image:inspect ]]; then\n'
        f"  printf '%s\\n' {candidate_id!r}\n"
        "  exit 0\n"
        "fi\n"
        'if [[ "$1:$2" == container:inspect ]]; then exit 0; fi\n'
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    active = runtime / "host-state" / "active-image.tsv"
    active.write_text(
        f"schema\tagent-canon.active-image.v1\nimage-ref\tactive\nimage-id\t{old_id}\n",
        encoding="utf-8",
    )
    hooks = {
        "classify": (
            "_agent_canon_classify_existing_container() { "
            f"printf '%s\\n' classify >> {str(callbacks)!r}; return {failure_rc}; }}"
        ),
        "prune": (
            "_agent_canon_classify_existing_container() { "
            "AGENT_CANON_OBSERVED_CONTAINER_ID=old; "
            "AGENT_CANON_OBSERVED_CONTAINER_RUNTIME=shared-v1; "
            "AGENT_CANON_OBSERVED_CONTAINER_CONTROL=$(_agent_canon_control_digest); }\n"
            "_agent_canon_prune_stale_target_manifest() { "
            f"printf '%s\\n' prune >> {str(callbacks)!r}; return {failure_rc}; }}"
        ),
        "validate": (
            "_agent_canon_classify_existing_container() { "
            "AGENT_CANON_OBSERVED_CONTAINER_ID=old; "
            "AGENT_CANON_OBSERVED_CONTAINER_RUNTIME=shared-v1; "
            "AGENT_CANON_OBSERVED_CONTAINER_CONTROL=$(_agent_canon_control_digest); }\n"
            "_agent_canon_prune_stale_target_manifest() { :; }\n"
            "_agent_canon_validate_target_manifest() { "
            f"printf '%s\\n' validate >> {str(callbacks)!r}; return {failure_rc}; }}"
        ),
        "require": (
            "_agent_canon_classify_existing_container() { "
            "AGENT_CANON_OBSERVED_CONTAINER_ID=old; "
            "AGENT_CANON_OBSERVED_CONTAINER_RUNTIME=shared-v1; "
            "AGENT_CANON_OBSERVED_CONTAINER_CONTROL=$(_agent_canon_control_digest); }\n"
            "_agent_canon_prune_stale_target_manifest() { :; }\n"
            "_agent_canon_validate_target_manifest() { :; }\n"
            "_agent_canon_write_rollback_plan() { :; }\n"
            "_agent_canon_use_active_image() { "
            f"AGENT_CANON_IMAGE_REF=active; AGENT_CANON_ACTIVE_IMAGE_ID={old_id}; "
            f"AGENT_CANON_EXPECTED_IMAGE_ID={old_id}; export AGENT_CANON_IMAGE_REF "
            "AGENT_CANON_ACTIVE_IMAGE_ID AGENT_CANON_EXPECTED_IMAGE_ID; }\n"
            "_agent_canon_require_existing_container_identity() { "
            f"printf '%s\\n' require >> {str(callbacks)!r}; return {failure_rc}; }}"
        ),
    }
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
AGENT_CANON_IMAGE_REF=candidate
AGENT_CANON_EXPECTED_IMAGE_ID={candidate_id}
export AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT AGENT_CANON_STATE_ROOT
export AGENT_CANON_DOCKER_CMD AGENT_CANON_IMAGE_REF AGENT_CANON_EXPECTED_IMAGE_ID
{hooks[failure_hook]}
_agent_canon_ensure_container() {{ printf '%s\\n' ensure >> {str(callbacks)!r}; return 0; }}
_agent_canon_run_controller() {{ printf '%s\\n' controller >> {str(callbacks)!r}; return 0; }}
_agent_canon_record_active_container() {{ printf '%s\\n' record >> {str(callbacks)!r}; return 0; }}
_agent_canon_install_global_links() {{ printf '%s\\n' links >> {str(callbacks)!r}; return 0; }}
_agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == failure_rc
    assert not any(
        operation.split(" ", 1)[0] in {"build", "stop", "rm", "create", "start"}
        for operation in calls.read_text(encoding="utf-8").splitlines()
    )
    assert not (state_root / "previous-image-id").exists()
    assert active.read_text(encoding="utf-8").endswith(f"image-id\t{old_id}\n")
    assert callbacks.read_text(encoding="utf-8").splitlines() == [failure_hook]


@pytest.mark.parametrize("failure_hook", ["classify", "prune", "validate", "require"])
def test_public_update_locked_propagates_gate_failure(
    tmp_path: Path, failure_hook: str
) -> None:
    """The public update transaction returns injected gate failures unchanged."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    (runtime / "host-state").mkdir(parents=True)
    state_root.mkdir()
    control = tmp_path / "control"
    control.mkdir()
    private_log = tmp_path / "agent-canon-log"
    private_log.mkdir()
    (state_root / "mounts.tsv").write_text("", encoding="utf-8")
    (state_root / "mounts.toml").write_text("", encoding="utf-8")
    (runtime / "source-sync" / "source-sync.json").parent.mkdir(
        parents=True, exist_ok=True
    )
    (runtime / "source-sync" / "source-sync.json").write_text("{}\n", encoding="utf-8")
    old_id = "sha256:" + "0" * 64
    candidate_id = "sha256:" + "1" * 64
    active = runtime / "host-state" / "active-image.tsv"
    if failure_hook != "classify":
        active.write_text(
            f"schema\tagent-canon.active-image.v1\n"
            f"image-ref\tactive\nimage-id\t{old_id}\n",
            encoding="utf-8",
        )
    calls = tmp_path / "docker.calls"
    callbacks = tmp_path / "callbacks"
    retained = tmp_path / "retained"
    control_digest = hashlib.sha256(str(control).encode("utf-8")).hexdigest()
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(calls)!r}\n"
        'if [[ "$1:$2" == image:inspect ]]; then\n'
        '  ref="${@: -1}"\n'
        f"  if [[ \"$ref\" == *rollback-* ]]; then [[ -f {str(retained)!r} ]] || exit 1; printf '%s\\n' {old_id!r}; "
        f"  else printf '%s\\n' {candidate_id!r}; fi\n"
        "  exit 0\n"
        "fi\n"
        'if [[ "$1" == tag ]]; then\n'
        f"  touch {str(retained)!r}\n  exit 0\n"
        "fi\n"
        'if [[ "$1:$2" == container:inspect ]]; then\n'
        '  format="${4:-}"\n'
        '  case "$format" in\n'
        "    *Config.Image*) printf 'active\\n' ;;\n"
        "    *'{{.Id}}'*) printf 'old-container\\n' ;;\n"
        "    *io.agent-canon.runtime*) printf 'shared-v1\\n' ;;\n"
        f"    *io.agent-canon.control-root-digest*) printf '%s\\n' {control_digest!r} ;;\n"
        "  esac\n"
        "  exit 0\n"
        "fi\n"
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    hooks = {
        "classify": "_agent_canon_classify_existing_container() { return 17; }",
        "prune": "_agent_canon_prune_stale_target_manifest() { return 18; }",
        "validate": "_agent_canon_validate_target_manifest() { return 19; }",
        "require": "_agent_canon_require_existing_container_identity() { return 20; }",
    }
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(private_log)!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
AGENT_CANON_ALLOW_BUILD=1
AGENT_CANON_FORCE_BUILD=1
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_STATE_ROOT AGENT_CANON_PRIVATE_LOG_ROOT AGENT_CANON_DOCKER_CMD
export AGENT_CANON_ALLOW_BUILD AGENT_CANON_FORCE_BUILD
_agent_canon_image() {{
  printf '%s\\n' candidate >> {str(callbacks)!r}
  AGENT_CANON_IMAGE_REF=candidate
  export AGENT_CANON_IMAGE_REF
}}
_agent_canon_classify_existing_container() {{
  AGENT_CANON_OBSERVED_CONTAINER_ID=old-container
  AGENT_CANON_OBSERVED_CONTAINER_RUNTIME=shared-v1
  AGENT_CANON_OBSERVED_CONTAINER_CONTROL=$(_agent_canon_control_digest)
}}
{hooks[failure_hook]}
_agent_canon_ensure_container() {{ printf '%s\\n' ensure >> {str(callbacks)!r}; return 0; }}
_agent_canon_run_controller() {{ printf '%s\\n' controller >> {str(callbacks)!r}; return 0; }}
_agent_canon_record_active_container() {{ printf '%s\\n' record >> {str(callbacks)!r}; return 0; }}
_agent_canon_install_global_links() {{ printf '%s\\n' links >> {str(callbacks)!r}; return 0; }}
_agent_canon_update_locked ''
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    expected_rc = {"classify": 17, "prune": 18, "validate": 19, "require": 20}[
        failure_hook
    ]
    assert completed.returncode == expected_rc
    docker_calls = calls.read_text(encoding="utf-8").splitlines()
    assert not any(
        operation.split(" ", 1)[0] in {"build", "stop", "rm", "create", "start"}
        for operation in docker_calls
    )
    assert not (state_root / "previous-image-id").exists()
    if active.exists():
        assert active.read_text(encoding="utf-8").endswith(f"image-id\t{old_id}\n")
    assert not (state_root / ".pending-rollback-plan.tsv").exists()
    callbacks_text = callbacks.read_text(encoding="utf-8") if callbacks.exists() else ""
    assert "ensure" not in callbacks_text
    assert "controller" not in callbacks_text
    assert "record" not in callbacks_text


def test_fake_docker_install_two_forced_updates_and_rollback_toggle(
    tmp_path: Path,
) -> None:
    """The real shell adapter preserves A, then B, across forced updates."""
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "agent-canon"
    home.mkdir()
    control.mkdir()
    create_source_checkout(repository)
    subprocess.run(
        ["git", "-C", str(repository), "update-ref", "refs/heads/main", "HEAD"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "set-url", "origin", str(repository)],
        check=True,
    )
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    state_path = tmp_path / "docker-state.json"
    environment = {
        **os.environ,
        "HOME": str(home),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(state_path),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
    }
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
    ]
    runtime = control / ".runtime"

    def run(*args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [*common, *args],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )

    def active_image() -> tuple[str, str]:
        values = dict(
            line.split("\t", 1)
            for line in (runtime / "host-state" / "active-image.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
        )
        return values["image-ref"], values["image-id"]

    def rollback_plan() -> tuple[str, str]:
        values = dict(
            line.split("\t", 1)
            for line in (runtime / "container-state" / "rollback-plan.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
            if "\t" in line
        )
        return values["image-ref"], values["image-id"]

    installed = run("install")
    assert installed.returncode == 0, installed.stderr
    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume = docker_state["volumes"][f"agent-canon-runtime-{control_digest}"]
    assert volume["UID"] == os.getuid()
    assert volume["GID"] == os.getgid()
    assert volume["Mode"] == "0700"
    assert volume["ResidentWriteReadback"] is True
    volume_root = Path(volume["Mountpoint"])

    def assert_volume_registry() -> None:
        registry = volume_root / "mount-registry.toml"
        assert registry.stat().st_mode & 0o777 == 0o444
        assert not os.access(registry, os.W_OK)

    assert_volume_registry()
    (volume_root / "host-mounts.tsv").write_text("stale\n", encoding="utf-8")
    copy_image = next(iter(docker_state["images"]))
    cleared = subprocess.run(
        [
            str(fake_docker),
            "run",
            "--rm",
            "--env",
            "AGENT_CANON_COPY_DIRECTION=clear",
            "--env",
            "AGENT_CANON_COPY_KIND=host-mounts",
            "--mount",
            f"type=volume,src={volume['Name']},dst=/var/lib/agent-canon",
            copy_image,
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert cleared.returncode == 0
    assert not (volume_root / "host-mounts.tsv").exists()
    target = tmp_path / "target"
    target.mkdir()
    added = subprocess.run(
        [
            *common,
            "target",
            "add",
            "--root",
            str(target),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert added.returncode == 0, added.stderr
    assert_volume_registry()
    target_digest = hashlib.sha256(str(target.resolve()).encode("utf-8")).hexdigest()
    smoke = subprocess.run(
        [
            *common,
            "tool",
            "run",
            "--root",
            str(target),
            "generate-agent-improvement-guide",
            "--",
            "--help",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
        timeout=120,
    )
    assert smoke.returncode == 0, smoke.stderr
    assert "usage: agent-canon generate-agent-improvement-guide" in smoke.stdout
    active_ref, image_a = active_image()
    # ``--local-build`` reuses an existing image reference by design. Advance
    # the fixture's actual image input between updates so the digest owner
    # selects a new environment image; the image-ID rollback oracle remains
    # meaningful without a FORCE_BUILD test-only escape hatch.
    bootstrap_link = repository / "bootstrap"
    if bootstrap_link.is_symlink():
        bootstrap_link.unlink()
    else:
        shutil.rmtree(bootstrap_link)
    shutil.copytree(ROOT / "bootstrap", bootstrap_link, symlinks=True)
    dockerfile = bootstrap_link / "container" / "image" / "Dockerfile"
    dockerfile.write_text(
        dockerfile.read_text(encoding="utf-8") + "\nENV AGENT_CANON_FIXTURE_ENV=B\n",
        encoding="utf-8",
    )
    subprocess.run(
        ["git", "-C", str(repository), "add", "bootstrap/container/image/Dockerfile"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "commit", "-qm", "fixture environment B"],
        check=True,
    )
    first = run("update", "--local-build")
    assert first.returncode == 0, first.stderr
    assert not first.stderr
    ref_b, image_b = active_image()
    assert ref_b != active_ref
    assert image_b != image_a
    assert_volume_registry()
    rollback_ref_a, rollback_id_a = rollback_plan()
    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    assert rollback_id_a == image_a
    assert docker_state["images"][rollback_ref_a]["Id"] == image_a

    dockerfile.write_text(
        dockerfile.read_text(encoding="utf-8") + "\nENV AGENT_CANON_FIXTURE_ENV=C\n",
        encoding="utf-8",
    )
    subprocess.run(
        ["git", "-C", str(repository), "add", "bootstrap/container/image/Dockerfile"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "commit", "-qm", "fixture environment C"],
        check=True,
    )
    second = run("update", "--local-build")
    assert second.returncode == 0, second.stderr
    assert not second.stderr
    ref_c, image_c = active_image()
    assert ref_c not in {active_ref, ref_b}
    assert image_c not in {image_a, image_b}
    assert_volume_registry()
    rollback_ref_b, rollback_id_b = rollback_plan()
    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    assert rollback_id_b == image_b
    assert docker_state["images"][rollback_ref_b]["Id"] == image_b

    rolled_back = run("rollback")
    assert rolled_back.returncode == 0, rolled_back.stderr
    assert not rolled_back.stderr
    rollback_active_ref, rollback_active_id = active_image()
    assert rollback_active_id == image_b
    assert rollback_active_ref == image_b
    container_name = (
        "agent-canon-tools-"
        + hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()[:16]
    )
    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    assert docker_state["containers"][container_name]["Config"]["Image"] == image_b
    assert any(
        mount["Destination"] == f"/targets/{target_digest}"
        for mount in docker_state["containers"][container_name]["Mounts"]
    )
    assert_volume_registry()
    assert (runtime / "container-state" / "mounts.tsv").is_file()
    rollback_again = run("rollback")
    assert rollback_again.returncode == 0, rollback_again.stderr
    assert active_image()[1] == image_c
    assert_volume_registry()


def test_existing_controller_volume_requires_state_label(tmp_path: Path) -> None:
    """Volume adoption rejects a record without the controller state label."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    control.mkdir()
    runtime.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {
                            "io.agent-canon.runtime": "shared-v1",
                            "io.agent-canon.control-root-digest": control_digest,
                        },
                        "Mountpoint": str(tmp_path / "volume"),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "state_volume_ownership_mismatch"


def test_fake_volume_initializer_rejects_image_copy_up_without_nocopy(
    tmp_path: Path,
) -> None:
    """A fresh volume copy-up leaves an unmarked runtime and fails closed."""
    runtime_root = tmp_path / "runtime"
    legacy = runtime_root / "container-state"
    legacy.mkdir(parents=True)
    control = tmp_path / "control"
    control.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {
                            "io.agent-canon.runtime": "shared-v1",
                            "io.agent-canon.control-root-digest": control_digest,
                            "io.agent-canon.state": "controller-v1",
                        },
                        "Mountpoint": str(tmp_path / f".fake-volume-{volume_name}"),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    docker = tmp_path / "docker-with-copy-up"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "args=()\n"
        'for argument in "$@"; do\n'
        '  if [[ "$argument" == *,volume-nocopy ]]; then\n'
        "    argument=${argument%,volume-nocopy}\n"
        "  fi\n"
        '  args+=("$argument")\n'
        "done\n"
        f'exec {shlex.quote(str(ROOT / "tests/bootstrap/fake_docker.py"))} "${{args[@]}}"\n',
        encoding="utf-8",
    )
    docker.chmod(0o755)
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(docker)!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime_root)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(legacy)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "state_volume_init_failed"
    assert "Docker exit 48" in json.loads(result.stderr)["detail"]
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    assert (volume_root / "runtime").is_dir()
    assert not (volume_root / ".agent-canon-controller-volume-v1").exists()


def test_fake_volume_initializer_preserves_readonly_legacy_source(
    tmp_path: Path,
) -> None:
    """The actual shell helper reads the legacy bind without mutating it."""
    runtime_root = tmp_path / "runtime"
    legacy = runtime_root / "container-state"
    legacy.mkdir(parents=True)
    (legacy / "state.json").write_text('{"legacy":true}\n', encoding="utf-8")
    (legacy / "state.json").chmod(0o400)
    legacy.chmod(0o500)
    control = tmp_path / "control"
    control.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {},
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    # Isolate the helper's read-only import; the caller's later cleanup is separate.
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime_root)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(legacy)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "_agent_canon_drop_legacy_controller_state() { :; }; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 0, result.stderr
    assert (legacy / "state.json").read_text(encoding="utf-8") == '{"legacy":true}\n'
    assert (legacy / "state.json").stat().st_mode & 0o777 == 0o400
    assert legacy.stat().st_mode & 0o777 == 0o500
    volume_state = tmp_path / f".fake-volume-{volume_name}" / "runtime" / "state.json"
    assert volume_state.read_text(encoding="utf-8") == '{"legacy":true}\n'
    assert (
        tmp_path
        / f".fake-volume-{volume_name}"
        / "runtime"
        / "spool"
        / "private-feedback"
    ).is_dir()
    state = json.loads(state_path.read_text(encoding="utf-8"))
    assert state["volumes"][volume_name]["Mode"] == "0700"
    assert state["volumes"][volume_name]["UID"] == os.getuid()
    assert state["volumes"][volume_name]["GID"] == os.getgid()


def test_fake_marked_volume_adopts_divergent_legacy_state(tmp_path: Path) -> None:
    """A marked volume is adopted without comparing evolved host legacy state."""
    runtime_root = tmp_path / "runtime"
    legacy = runtime_root / "container-state"
    (legacy / "receipts").mkdir(parents=True)
    (legacy / "receipts" / "old.json").write_text("host-only\n", encoding="utf-8")
    (legacy / "spool").mkdir()
    (legacy / "spool" / "host-only").write_text("preserve\n", encoding="utf-8")
    control = tmp_path / "control"
    control.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    (volume_root / "runtime" / "receipts").mkdir(parents=True)
    preserved_files = {
        "runtime/state.json": "state-owned\n",
        "runtime/receipts/current.json": "receipts-owned\n",
        "runtime/generations/current.tsv": "generations-owned\n",
        "runtime/tasks/current.json": "tasks-owned\n",
        "spool/owned.txt": "spool-owned\n",
        "archive/owned.txt": "archive-owned\n",
        "cache/owned.txt": "cache-owned\n",
        "codex-home/owned.txt": "codex-owned\n",
    }
    for directory in (
        "runtime/generations",
        "runtime/tasks",
        "spool",
        "archive",
        "cache",
        "codex-home",
    ):
        (volume_root / directory).mkdir(parents=True)
    for relative, content in preserved_files.items():
        (volume_root / relative).write_text(content, encoding="utf-8")
    legacy_source_sync = volume_root / "source-sync.json"
    legacy_source_sync.write_text("legacy-source-sync\n", encoding="utf-8")
    preserved_sibling = volume_root / "preserved-sibling"
    preserved_sibling.mkdir()
    (preserved_sibling / "content.txt").write_text("keep\n", encoding="utf-8")
    for directory in (
        volume_root,
        volume_root / "runtime",
        volume_root / "spool",
        volume_root / "archive",
        volume_root / "cache",
        volume_root / "codex-home",
    ):
        directory.chmod(0o755)
    (volume_root / ".agent-canon-controller-volume-v1").write_text(
        f"agent-canon-controller-volume/v1\n{control_digest}\n", encoding="utf-8"
    )
    (volume_root / ".agent-canon-controller-volume-v1").chmod(0o640)
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {
                            "io.agent-canon.runtime": "shared-v1",
                            "io.agent-canon.control-root-digest": control_digest,
                            "io.agent-canon.state": "controller-v1",
                        },
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime_root)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(legacy)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 0, result.stderr
    for relative, content in preserved_files.items():
        assert (volume_root / relative).read_text(encoding="utf-8") == content
    assert not legacy_source_sync.exists()
    assert (preserved_sibling / "content.txt").read_text(encoding="utf-8") == "keep\n"
    assert (volume_root / "exchange").is_dir()
    assert (volume_root / "private-log").is_dir()
    assert (volume_root / "runtime" / "spool" / "private-feedback").is_dir()
    for directory in (
        volume_root,
        volume_root / "runtime",
        volume_root / "runtime" / "spool",
        volume_root / "runtime" / "spool" / "private-feedback",
        volume_root / "exchange",
        volume_root / "private-log",
    ):
        assert directory.stat().st_mode & 0o777 == 0o700
    assert (
        volume_root / ".agent-canon-controller-volume-v1"
    ).stat().st_mode & 0o777 == 0o600
    assert (legacy / "spool" / "host-only").read_text(encoding="utf-8") == "preserve\n"
    state = json.loads(state_path.read_text(encoding="utf-8"))
    assert state["volumes"][volume_name]["Mode"] == "0700"
    assert state["volumes"][volume_name]["UID"] == os.getuid()
    assert state["volumes"][volume_name]["GID"] == os.getgid()


def test_fake_healthy_marked_volume_reuses_without_recursive_normalization(
    tmp_path: Path,
) -> None:
    """The actual shell trusts healthy managed roots without walking descendants."""
    control = tmp_path / "control"
    legacy = tmp_path / "legacy-state"
    control.mkdir()
    legacy.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    managed = (
        volume_root,
        volume_root / "runtime",
        volume_root / "runtime" / "receipts",
        volume_root / "runtime" / "generations",
        volume_root / "runtime" / "tasks",
        volume_root / "runtime" / "spool",
        volume_root / "runtime" / "spool" / "private-feedback",
        volume_root / "exchange",
        volume_root / "spool",
        volume_root / "archive",
        volume_root / "cache",
        volume_root / "codex-home",
        volume_root / "private-log",
    )
    for directory in managed:
        directory.mkdir(parents=True, exist_ok=True)

    cached_child = volume_root / "cache" / "cargo" / "objects"
    task_child = volume_root / "runtime" / "tasks" / "task-1"
    cached_child.mkdir(parents=True)
    task_child.mkdir(parents=True)
    (cached_child / "payload").write_text("cached\n", encoding="utf-8")
    (task_child / "payload").write_text("task\n", encoding="utf-8")
    cached_child.parent.chmod(0o750)
    cached_child.chmod(0o750)
    task_child.chmod(0o750)
    for directory in managed:
        directory.chmod(0o700)

    marker = volume_root / ".agent-canon-controller-volume-v1"
    marker.write_text(
        f"agent-canon-controller-volume/v1\n{control_digest}\n", encoding="utf-8"
    )
    marker.chmod(0o600)
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {
                            "io.agent-canon.runtime": "shared-v1",
                            "io.agent-canon.control-root-digest": control_digest,
                            "io.agent-canon.state": "controller-v1",
                        },
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )

    wrapper_bin = tmp_path / "wrappers"
    wrapper_bin.mkdir()
    trace = tmp_path / "recursive-operations.log"
    for command in ("find", "chown"):
        executable = shutil.which(command)
        assert executable is not None
        if command == "find":
            trace_case = (
                'case "$*" in *"-exec chmod 700"*) '
                "printf 'recursive-find\\n' >> "
                f"{shlex.quote(str(trace))};; esac\n"
            )
        else:
            trace_case = (
                'case " $* " in *" -R "*) '
                "printf 'recursive-chown\\n' >> "
                f"{shlex.quote(str(trace))};; esac\n"
            )
        wrapper = wrapper_bin / command
        wrapper.write_text(
            "#!/bin/sh\n" + trace_case + f'exec {shlex.quote(executable)} "$@"\n',
            encoding="utf-8",
        )
        wrapper.chmod(0o755)

    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(legacy)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(legacy)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_DOCKER_STATE": str(state_path),
            "FAKE_DOCKER_VOLUME_INIT_TRACE": str(trace),
            "PATH": f"{wrapper_bin}{os.pathsep}{os.environ['PATH']}",
        },
    )

    assert result.returncode == 0, result.stderr
    assert not trace.exists()
    assert cached_child.stat().st_mode & 0o777 == 0o750
    assert task_child.stat().st_mode & 0o777 == 0o750
    assert (cached_child / "payload").read_text(encoding="utf-8") == "cached\n"
    assert (task_child / "payload").read_text(encoding="utf-8") == "task\n"
    for directory in managed:
        assert directory.stat().st_mode & 0o777 == 0o700
    assert marker.stat().st_mode & 0o777 == 0o600
    volume_state = json.loads(state_path.read_text(encoding="utf-8"))["volumes"][
        volume_name
    ]
    assert volume_state["UID"] == os.getuid()
    assert volume_state["GID"] == os.getgid()
    assert volume_state["Mode"] == "0700"


def test_fake_marked_volume_rejects_invalid_marker(tmp_path: Path) -> None:
    """A marked volume with an invalid marker fails without creating paths."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    control.mkdir()
    runtime.mkdir()
    state_root.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    (volume_root / "runtime" / "receipts").mkdir(parents=True)
    (volume_root / "runtime" / "generations").mkdir(parents=True)
    (volume_root / "runtime" / "tasks").mkdir(parents=True)
    for directory in ("spool", "archive", "cache", "codex-home"):
        (volume_root / directory).mkdir()
    marker = volume_root / ".agent-canon-controller-volume-v1"
    marker.write_text(
        "agent-canon-controller-volume/v1\nwrong-digest\n", encoding="utf-8"
    )
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {
                            "io.agent-canon.runtime": "shared-v1",
                            "io.agent-canon.control-root-digest": control_digest,
                            "io.agent-canon.state": "controller-v1",
                        },
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(state_root)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "state_volume_init_failed"
    assert marker.read_text(encoding="utf-8") == (
        "agent-canon-controller-volume/v1\nwrong-digest\n"
    )
    assert not list(volume_root.glob(".agent-canon-marker-check.*"))
    assert not (volume_root / "exchange").exists()
    assert not (volume_root / "private-log").exists()


def test_state_volume_init_reports_native_docker_exit(tmp_path: Path) -> None:
    """Initializer failures retain the Docker stderr and native exit code."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    control.mkdir()
    runtime.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps({"images": {}, "containers": {}, "volumes": {}, "next": 1}),
        encoding="utf-8",
    )
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        'if [[ "$1" == run ]]; then\n'
        "  printf 'native state-volume failure\\n' >&2\n"
        "  exit 17\n"
        "fi\n"
        f'exec {str(ROOT / "tests/bootstrap/fake_docker.py")!r} "$@"\n',
        encoding="utf-8",
    )
    docker.chmod(0o755)
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(docker)!r}; "
                f"FAKE_DOCKER_STATE={str(state_path)!r}; export FAKE_DOCKER_STATE; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                "AGENT_CANON_IMAGE_REF=image; _agent_canon_init_state_volume"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert "native state-volume failure" in result.stderr
    receipt = json.loads(result.stderr.splitlines()[-1])
    assert receipt["code"] == "state_volume_init_failed"
    assert "Docker exit 17" in receipt["detail"]


def test_target_add_init_failure_restores_previous_fake_resident(
    tmp_path: Path,
) -> None:
    """Initializer failure aborts target replacement and restores the prior resident."""
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "agent-canon"
    home.mkdir()
    control.mkdir()
    create_source_checkout(repository)
    subprocess.run(
        ["git", "-C", str(repository), "update-ref", "refs/heads/main", "HEAD"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "set-url", "origin", str(repository)],
        check=True,
    )
    state_path = tmp_path / "docker-state.json"
    fake_docker = ROOT / "tests/bootstrap/fake_docker.py"
    environment = {
        **os.environ,
        "HOME": str(home),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(state_path),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
    }
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
    ]
    installed = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert installed.returncode == 0, installed.stderr
    state = json.loads(state_path.read_text(encoding="utf-8"))
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    container_name = f"agent-canon-tools-{control_digest[:16]}"
    old_container = state["containers"][container_name]
    old_image = old_container["Config"]["Image"]
    old_mounts = list(old_container["Mounts"])
    target = tmp_path / "target"
    target.mkdir()
    failed_environment = {**environment, "FAKE_DOCKER_FAIL_STATE_VOLUME_INIT_ONCE": "1"}
    failed = subprocess.run(
        [*common, "target", "add", "--root", str(target), "--mode", "read-only"],
        check=False,
        capture_output=True,
        text=True,
        env=failed_environment,
    )
    assert failed.returncode == 2
    assert '"code":"state_volume_init_failed"' in failed.stderr
    state = json.loads(state_path.read_text(encoding="utf-8"))
    restored = state["containers"][container_name]
    assert restored["Config"]["Image"] == old_image
    assert restored["Mounts"] == old_mounts
    assert (control / ".runtime" / "container-state" / "mounts.tsv").read_text(
        encoding="utf-8"
    ) == ""


def test_concurrent_target_add_serializes_resident_replacement(
    tmp_path: Path,
) -> None:
    """Concurrent public target adds commit both mounts through one resident."""
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "agent-canon"
    home.mkdir()
    control.mkdir()
    create_source_checkout(repository)
    subprocess.run(
        ["git", "-C", str(repository), "update-ref", "refs/heads/main", "HEAD"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "set-url", "origin", str(repository)],
        check=True,
    )
    state_path = tmp_path / "docker-state.json"
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    environment = {
        **os.environ,
        "HOME": str(home),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(state_path),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
    }
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
    ]
    installed = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert installed.returncode == 0, installed.stderr

    existing_target = tmp_path / "existing-target"
    first_target = tmp_path / "first-target"
    second_target = tmp_path / "second-target"
    for target in (existing_target, first_target, second_target):
        target.mkdir()
    seeded = subprocess.run(
        [
            *common,
            "target",
            "add",
            "--root",
            str(existing_target),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert seeded.returncode == 0, seeded.stderr

    tracker = tmp_path / "target-add-tracker"
    tracker.mkdir()
    wrapper = tmp_path / "docker-with-target-tracker"
    # The controller commit is a top-level Docker `exec` call.
    wrapper.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"fake_docker={str(fake_docker)!r}\n"
        f"tracker={str(tracker)!r}\n"
        'target_id="${AGENT_CANON_TEST_TARGET_ID:-}"\n'
        'transaction="$tracker/$target_id"\n'
        'if [[ -n "$target_id" && "$1:$2" == "container:inspect" && ! -e "$transaction.active" ]]; then\n'
        '  exec 9>"$tracker/counter.lock"\n'
        "  flock -x 9\n"
        "  count=0\n"
        '  [[ ! -f "$tracker/active.count" ]] || read -r count < "$tracker/active.count"\n'
        "  count=$((count + 1))\n"
        '  printf "%s\\n" "$count" > "$tracker/active.count"\n'
        '  if ((count > 1)); then : > "$tracker/overlap"; fi\n'
        '  : > "$transaction.active"\n'
        "  flock -u 9\n"
        "  exec 9>&-\n"
        "  sleep 0.05\n"
        "fi\n"
        'if "$fake_docker" "$@"; then rc=0; else rc=$?; fi\n'
        'if [[ -n "$target_id" && "$1" == exec && "$*" == *"target add"* && $rc -eq 0 ]]; then\n'
        '  : > "$transaction.committed"\n'
        "fi\n"
        'if [[ -n "$target_id" && "$1:$2" == "container:inspect" && "$*" == *Mounts* && -e "$transaction.committed" && -e "$transaction.active" ]]; then\n'
        '  exec 9>"$tracker/counter.lock"\n'
        "  flock -x 9\n"
        '  read -r count < "$tracker/active.count"\n'
        "  count=$((count - 1))\n"
        '  printf "%s\\n" "$count" > "$tracker/active.count"\n'
        '  rm -f -- "$transaction.active" "$transaction.committed"\n'
        "  flock -u 9\n"
        "  exec 9>&-\n"
        "fi\n"
        'exit "$rc"\n',
        encoding="utf-8",
    )
    wrapper.chmod(0o755)

    def target_command(target: Path, target_id: str) -> subprocess.Popen[str]:
        return subprocess.Popen(
            [
                *common,
                "target",
                "add",
                "--root",
                str(target),
                "--mode",
                "read-only",
            ],
            env={
                **environment,
                "AGENT_CANON_DOCKER": str(wrapper),
                "AGENT_CANON_TEST_TARGET_ID": target_id,
            },
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

    first = target_command(first_target, "first")
    second = target_command(second_target, "second")
    first_stdout, first_stderr = first.communicate(timeout=120)
    second_stdout, second_stderr = second.communicate(timeout=120)
    assert first.returncode == 0, first_stderr or first_stdout
    assert second.returncode == 0, second_stderr or second_stdout
    assert json.loads(first_stdout)["code"] == "target_registered"
    assert json.loads(second_stdout)["code"] == "target_registered"
    assert not (tracker / "overlap").exists()
    assert (tracker / "active.count").read_text(encoding="utf-8").strip() == "0"

    runtime = control / ".runtime"
    mount_rows = [
        line.split("\t")
        for line in (runtime / "container-state" / "mounts.tsv")
        .read_text(encoding="utf-8")
        .splitlines()
    ]
    expected_targets = {
        str(target.resolve())
        for target in (existing_target, first_target, second_target)
    }
    assert {row[2] for row in mount_rows} == expected_targets
    assert all(row[0] == "target" and row[4] == "read-only" for row in mount_rows)
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    imported_host_mounts = (
        state_path.parent / f".fake-volume-{volume_name}" / "host-mounts.tsv"
    )
    assert imported_host_mounts.read_text(encoding="utf-8") == (
        runtime / "container-state" / "mounts.tsv"
    ).read_text(encoding="utf-8")

    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    container_name = f"agent-canon-tools-{control_digest[:16]}"
    assert set(docker_state["containers"]) == {container_name}
    resident = docker_state["containers"][container_name]
    assert resident["State"]["Running"] is True
    assert resident["State"]["Health"]["Status"] == "healthy"
    target_mounts = {
        mount["Source"]: mount
        for mount in resident["Mounts"]
        if mount["Source"] in expected_targets
    }
    assert set(target_mounts) == expected_targets
    assert all(mount["RW"] is False for mount in target_mounts.values())


def test_volume_copy_runs_embedded_helper_with_real_posix_shell(tmp_path: Path) -> None:
    """The exact Docker run argv executes the embedded copy script with /bin/sh."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    codex_stage = tmp_path / "codex-stage"
    guide_stage = tmp_path / "guide-stage"
    dashboard_stage = tmp_path / "dashboard-stage"
    volume_root = tmp_path / "volume"
    fake_install = tmp_path / "fake-install"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    codex_stage.mkdir()
    guide_stage.mkdir()
    dashboard_stage.mkdir()
    (fake_install / ".codex" / "personal" / "skills" / "managed").mkdir(parents=True)
    (fake_install / ".codex" / "config.toml").write_text("config\n", encoding="utf-8")
    (
        fake_install / ".codex" / "personal" / "skills" / "managed" / "SKILL.md"
    ).write_text("skill\n", encoding="utf-8")
    (volume_root / "exchange").mkdir(parents=True)
    (volume_root / "codex-home").mkdir(parents=True)
    (volume_root / "codex-home" / "config.toml").symlink_to(
        fake_install / ".codex" / "config.toml"
    )
    (volume_root / "codex-home" / "skills").mkdir()
    (volume_root / "codex-home" / "skills" / "managed").mkdir()
    (volume_root / "codex-home" / "skills" / "managed" / "SKILL.md").symlink_to(
        fake_install / ".codex" / "personal" / "skills" / "managed" / "SKILL.md"
    )
    (codex_stage / "config.toml").write_text("stale\n", encoding="utf-8")
    (volume_root / "exchange" / "mounts.tsv").write_text("target\n", encoding="utf-8")
    (volume_root / "exchange" / "mounts.toml").write_text(
        'schema = "agent-canon.mount-registry.v2"\n', encoding="utf-8"
    )
    volume_name = "agent-canon-runtime-real-shell"
    docker = tmp_path / "docker-real-shell"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        "script= input= volume= copy_name=\n"
        'while [ "$#" -gt 0 ]; do\n'
        '  case "$1" in\n'
        "    --name) shift; copy_name=$1 ;;\n"
        "    --mount)\n"
        "      shift\n"
        "      spec=$1\n"
        '      case "$spec" in\n'
        "        type=volume,src=*,dst=/var/lib/agent-canon)\n"
        "          volume=${spec#type=volume,src=}; volume=${volume%,dst=/var/lib/agent-canon} ;;\n"
        "        type=volume,src=*,dst=/var/lib/agent-canon,readonly)\n"
        "          volume=${spec#type=volume,src=}; volume=${volume%,dst=/var/lib/agent-canon,readonly} ;;\n"
        "        type=bind,src=*,dst=/agent-canon-copy-input,readonly)\n"
        "          input=${spec#type=bind,src=}; input=${input%,dst=/agent-canon-copy-input,readonly} ;;\n"
        "        type=bind,src=*,dst=/agent-canon-copy-output)\n"
        "          exit 91 ;;\n"
        "      esac ;;\n"
        '    --env) shift; export "$1" ;;\n'
        "    -c) shift; script=$1 ;;\n"
        "  esac\n"
        "  shift\n"
        "done\n"
        '[ "$volume" = "$FAKE_VOLUME_NAME" ]\n'
        '[ -n "$script" ]\n'
        'script=$(printf "%s" "$script" | sed -e "s|/var/lib/agent-canon|$FAKE_VOLUME_ROOT|g" -e "s|/agent-canon-copy-input|$input|g")\n'
        "export FAKE_COPY_NAME=$copy_name\n"
        'if [ -n "${FAKE_VOLUME_IMPORT_BARRIER:-}" ] &&\n'
        '   [ "${AGENT_CANON_COPY_DIRECTION:-}" = import ] &&\n'
        '   [ "${AGENT_CANON_COPY_KIND:-}" = mount-registry ]; then\n'
        '  script=$(printf "%s" "$script" | sed -e \'s/\\$\\$/1/g\')\n'
        "  barrier_function='mv() {\n"
        '    if [ "$1" = "-fT" ] && [ "$2" = "--" ] &&\n'
        '       [ "$4" = "$FAKE_VOLUME_ROOT/mount-registry.toml" ]; then\n'
        '      : > "$FAKE_VOLUME_IMPORT_BARRIER/arrived-$FAKE_COPY_NAME"\n'
        '      while [ "$(find "$FAKE_VOLUME_IMPORT_BARRIER" -type f -name "arrived-*" | wc -l)" -lt 2 ]; do\n'
        "        sleep 0.01\n"
        "      done\n"
        "    fi\n"
        '    command mv "$@"\n'
        "  }'\n"
        '  script="$barrier_function\n$script"\n'
        "fi\n"
        'exec /bin/sh -c "$script"\n',
        encoding="utf-8",
    )
    docker.chmod(0o755)
    common = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_DOCKER_CMD={str(docker)!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(fake_install)!r}; "
        f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
        f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
        "AGENT_CANON_IMAGE_REF=image; "
    )
    parallel_import_source = tmp_path / "parallel-mounts.toml"
    parallel_import_source.write_text('schema = "parallel"\n', encoding="utf-8")
    parallel_import_destination = volume_root / "mount-registry.toml"
    parallel_import_destination.write_text('schema = "stale"\n', encoding="utf-8")
    parallel_import_barrier = tmp_path / "parallel-import-barrier"
    parallel_import_barrier.mkdir()
    import_command = (
        common
        + f"_agent_canon_volume_copy import mount-registry {str(parallel_import_source)!r}"
    )
    parallel_environment = {
        **os.environ,
        "FAKE_VOLUME_NAME": volume_name,
        "FAKE_VOLUME_ROOT": str(volume_root),
        "FAKE_VOLUME_IMPORT_BARRIER": str(parallel_import_barrier),
    }
    importers = [
        subprocess.Popen(
            ["bash", "-c", import_command],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=parallel_environment,
        )
        for _ in range(2)
    ]
    import_results = []
    try:
        import_results = [process.communicate(timeout=30) for process in importers]
    finally:
        for process in importers:
            if process.poll() is None:
                process.kill()
                process.communicate(timeout=10)
    assert [process.returncode for process in importers] == [0, 0], import_results
    assert parallel_import_destination.read_text(encoding="utf-8") == (
        'schema = "parallel"\n'
    )
    assert len(list(parallel_import_barrier.glob("arrived-*"))) == 2
    assert list(volume_root.glob("mount-registry.toml.*")) == []

    result = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export projection {str(stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert result.returncode == 0, result.stderr
    assert (stage / "mounts.tsv").read_text(encoding="utf-8") == "target\n"
    assert (
        (stage / "mounts.toml")
        .read_text(encoding="utf-8")
        .startswith('schema = "agent-canon.mount-registry.v2"')
    )
    guide_source = volume_root / "runtime" / "reports" / "agent-improvement-guide"
    guide_source.mkdir(parents=True)
    (guide_source / "agent-improvement-guide-123-1.md").write_text(
        "# guide\n", encoding="utf-8"
    )
    guide_export = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export guide {str(guide_stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert guide_export.returncode == 0, guide_export.stderr
    assert (guide_stage / "agent-improvement-guide-123-1.md").read_text(
        encoding="utf-8"
    ) == "# guide\n"
    dashboard_source = (
        volume_root
        / "runtime"
        / "reports"
        / "agent-runtime-dashboard"
        / "agent-runtime-dashboard-123-1.md"
    )
    dashboard_source.parent.mkdir(parents=True)
    dashboard_source.write_text("# dashboard\n", encoding="utf-8")
    dashboard_target = dashboard_stage / "agent-runtime-dashboard-123-1.md"
    dashboard_target.write_text("# stale dashboard\n", encoding="utf-8")
    dashboard_sentinel = dashboard_stage / "keep.txt"
    dashboard_sentinel.write_text("preserve me\n", encoding="utf-8")
    dashboard_export = subprocess.run(
        [
            "bash",
            "-c",
            common
            + (
                f"_agent_canon_volume_copy export dashboard "
                f"{str(dashboard_stage)!r} 123-1"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert dashboard_export.returncode == 0, dashboard_export.stderr
    assert dashboard_target.read_text(encoding="utf-8") == "# dashboard\n"
    assert dashboard_sentinel.read_text(encoding="utf-8") == "preserve me\n"
    bad_dashboard_stage = tmp_path / "bad-dashboard-stage"
    bad_dashboard_stage.mkdir()
    bad_dashboard_source = dashboard_source.parent / "agent-runtime-dashboard-bad.md"
    bad_dashboard_source.symlink_to(dashboard_source)
    bad_dashboard_export = subprocess.run(
        [
            "bash",
            "-c",
            common
            + (
                f"_agent_canon_volume_copy export dashboard "
                f"{str(bad_dashboard_stage)!r} bad"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert bad_dashboard_export.returncode == 2
    assert json.loads(bad_dashboard_export.stderr)["code"] == "volume_copy_failed"
    assert not (bad_dashboard_stage / "agent-runtime-dashboard-bad.md").exists()

    dashboard_destination = control / "dashboard-route"
    (control / ".runtime" / "host-state").mkdir(parents=True)
    (control / ".runtime" / "host-state" / "replacement.lock").touch()
    dashboard_route = subprocess.run(
        [
            "bash",
            "-c",
            " ".join(
                (
                    f"source {str(ADAPTER)!r};",
                    f"AGENT_CANON_DOCKER={str(docker)!r};",
                    f"AGENT_CANON_DOCKER_CMD={str(docker)!r};",
                    "_agent_canon_prepare_host_runtime() {",
                    f"AGENT_CANON_STATE_ROOT={str(runtime)!r};",
                    f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r};",
                    "export AGENT_CANON_STATE_ROOT AGENT_CANON_STATE_VOLUME_NAME;",
                    "};",
                    "_agent_canon_volume_copy() { "
                    "printf 'route=%s|%s|%s|%s\\n' \"$@\"; };",
                    "_agent_canon_use_active_image() { :; };",
                    "_agent_canon_ensure_container() { printf fake-container; };",
                    "_agent_canon_rewrite_target_args() { :; };",
                    f"bootstrap_host_entrypoint {str(fake_install)!r}",
                    f"--control-parent-root {str(control)!r}",
                    "tool export dashboard --destination",
                    f"{str(dashboard_destination)!r} --run-id 123-1",
                )
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert dashboard_route.returncode == 0, dashboard_route.stderr
    assert (
        f"route=export|dashboard|{dashboard_destination}|123-1"
        in dashboard_route.stdout
    )

    outside = tmp_path / "outside-guide"
    outside.mkdir()
    sentinel = outside / "sentinel"
    sentinel.write_text("untouched\n", encoding="utf-8")
    (fake_install / ".runtime").mkdir()
    rejected = subprocess.run(
        [
            "bash",
            "-c",
            " ".join(
                (
                    f"source {str(ADAPTER)!r};",
                    f"AGENT_CANON_DOCKER={str(docker)!r};",
                    f"AGENT_CANON_DOCKER_CMD={str(docker)!r};",
                    "_agent_canon_prepare_host_runtime() {",
                    f"AGENT_CANON_STATE_ROOT={str(runtime)!r};",
                    f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r};",
                    "export AGENT_CANON_STATE_ROOT AGENT_CANON_STATE_VOLUME_NAME;",
                    "};",
                    "_agent_canon_use_active_image() { :; };",
                    "_agent_canon_ensure_container() { printf fake-container; };",
                    "_agent_canon_rewrite_target_args() { :; };",
                    f"bootstrap_host_entrypoint {str(fake_install)!r}",
                    f"--control-parent-root {str(control)!r}",
                    "tool export guide --destination",
                    str(outside),
                )
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert rejected.returncode == 2
    assert json.loads(rejected.stderr)["code"] == "volume_copy_destination_invalid"
    assert sentinel.read_text(encoding="utf-8") == "untouched\n"
    codex_export = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export codex-home {str(codex_stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert codex_export.returncode == 0, codex_export.stderr
    assert codex_stage.is_dir()
    assert (codex_stage / "config.toml").is_symlink()
    assert (codex_stage / "config.toml").resolve() == (
        fake_install / ".codex" / "config.toml"
    ).resolve()
    assert (codex_stage / "skills" / "managed" / "SKILL.md").is_symlink()
    assert (codex_stage / "skills" / "managed" / "SKILL.md").resolve() == (
        fake_install / ".codex" / "personal" / "skills" / "managed" / "SKILL.md"
    ).resolve()
    (volume_root / "codex-home" / "agents").mkdir()
    (volume_root / "codex-home" / "agents" / "current.toml").write_text(
        "current\n", encoding="utf-8"
    )
    (codex_stage / "config.toml").unlink()
    (codex_stage / "config.toml").write_text("old\n", encoding="utf-8")
    (codex_stage / "agents").mkdir()
    (codex_stage / "agents" / "old.toml").write_text("old\n", encoding="utf-8")
    codex_failed = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export codex-home {str(codex_stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
            "AGENT_CANON_TEST_VOLUME_EXPORT_FAIL_AFTER": "codex-home",
        },
    )
    assert codex_failed.returncode == 2
    assert json.loads(codex_failed.stderr)["code"] == "volume_export_failed"
    assert (codex_stage / "config.toml").read_text(encoding="utf-8") == "old\n"
    assert (codex_stage / "agents" / "old.toml").read_text(encoding="utf-8") == "old\n"
    assert not (codex_stage / "agents" / "current.toml").exists()
    (volume_root / "codex-home" / "config.toml").unlink()
    (volume_root / "codex-home" / "config.toml").symlink_to("relative-config.toml")
    relative_rejected = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export codex-home {str(codex_stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert relative_rejected.returncode == 2
    assert json.loads(relative_rejected.stderr)["code"] == "volume_copy_failed"
    (volume_root / "codex-home" / "config.toml").unlink()
    (volume_root / "codex-home" / "config.toml").symlink_to(
        fake_install / ".codex" / "config.toml"
    )
    (volume_root / "codex-home" / "unexpected").symlink_to(tmp_path / "outside")
    rejected = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export codex-home {str(codex_stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_VOLUME_NAME": volume_name,
            "FAKE_VOLUME_ROOT": str(volume_root),
        },
    )
    assert rejected.returncode == 2
    assert json.loads(rejected.stderr)["code"] == "volume_copy_failed"
    assert codex_stage.is_dir()


def test_failed_eval_collection_still_exports_its_spool(tmp_path: Path) -> None:
    """Producer failure retains the diagnostic spool through the typed export."""
    repository = tmp_path / "repository"
    control = tmp_path / "control"
    route_log = tmp_path / "volume-copy-route.txt"
    repository.mkdir()
    control.mkdir()
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_DOCKER=/bin/false
export AGENT_CANON_DOCKER
_agent_canon_use_active_image() {{ :; }}
_agent_canon_ensure_container() {{ printf fake-container; }}
_agent_canon_rewrite_target_args() {{ :; }}
_agent_canon_volume_copy() {{
  printf '%s\\t%s\\t%s\\t%s\\n' "$@" >> {str(route_log)!r}
}}
bootstrap_host_entrypoint {str(repository)!r} \\
  --control-parent-root {str(control)!r} \\
  eval collect --root {str(repository)!r} --run-id failed-run
printf 'result=%s\\n' "$?"
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )

    assert result.returncode == 0, result.stderr
    assert "result=1" in result.stdout
    assert (
        f"export\teval\t{control / '.runtime' / 'container-state' / 'spool'}"
        "\tfailed-run\n"
    ) in route_log.read_text(encoding="utf-8")


def test_volume_export_rejects_fifo_before_publish(tmp_path: Path) -> None:
    """A FIFO in a bounded tree export cannot reach the host projection."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (stage / "old.txt").write_text("keep\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    skill = volume_root / "spool" / "fifo-test"
    skill.mkdir(parents=True)
    os.mkfifo(skill / "unexpected.fifo")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_IMAGE_REF=image; "
                f"_agent_canon_volume_copy export eval {str(stage)!r} fifo-test"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "volume_export_invalid"
    assert (stage / "old.txt").read_text(encoding="utf-8") == "keep\n"


def test_volume_export_list_failure_is_typed_and_preserves_destination(
    tmp_path: Path,
) -> None:
    """A malformed tar stream fails before touching the existing projection."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (stage / "old.txt").write_text("keep\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    (volume_root / "exchange").mkdir(parents=True)
    (volume_root / "exchange" / "mounts.tsv").write_text("", encoding="utf-8")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_IMAGE_REF=image; "
                f"_agent_canon_volume_copy export projection {str(stage)!r}"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_DOCKER_STATE": str(state_path),
            "FAKE_DOCKER_MALFORMED_TAR": "1",
        },
    )
    assert result.returncode == 2
    assert json.loads(result.stderr.splitlines()[-1])["code"] == "volume_export_failed"
    assert (stage / "old.txt").read_text(encoding="utf-8") == "keep\n"


def test_projection_later_move_failure_restores_exact_previous_state(
    tmp_path: Path,
) -> None:
    """A later fixed-file move failure restores all prior files and absences."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (stage / "mounts.toml").write_text("old-toml\n", encoding="utf-8")
    (stage / "mounts.tsv").write_text("old-tsv\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    exchange = volume_root / "exchange"
    exchange.mkdir(parents=True)
    (exchange / "mounts.toml").write_text("new-toml\n", encoding="utf-8")
    (exchange / "mounts.tsv").write_text("new-tsv\n", encoding="utf-8")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_IMAGE_REF=image; "
                f"_agent_canon_volume_copy export projection {str(stage)!r}"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_DOCKER_STATE": str(state_path),
            "AGENT_CANON_TEST_VOLUME_EXPORT_FAIL_AFTER": "mounts.toml",
        },
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "volume_export_failed"
    assert (stage / "mounts.toml").read_text(encoding="utf-8") == "old-toml\n"
    assert (stage / "mounts.tsv").read_text(encoding="utf-8") == "old-tsv\n"
    assert not (stage / "rollback-plan.tsv").exists()
    assert not (stage / "rollback-mounts.tsv").exists()
    backup_failed = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_IMAGE_REF=image; "
                f"_agent_canon_volume_copy export projection {str(stage)!r}"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "FAKE_DOCKER_STATE": str(state_path),
            "AGENT_CANON_TEST_VOLUME_EXPORT_FAIL_BACKUP": "mounts.tsv",
        },
    )
    assert backup_failed.returncode == 2
    assert json.loads(backup_failed.stderr)["code"] == "volume_export_failed"
    assert (stage / "mounts.toml").read_text(encoding="utf-8") == "old-toml\n"
    assert (stage / "mounts.tsv").read_text(encoding="utf-8") == "old-tsv\n"
    assert not (stage / "rollback-plan.tsv").exists()
    assert not (stage / "rollback-mounts.tsv").exists()


def test_private_feedback_volume_copy_uses_canonical_subtree(tmp_path: Path) -> None:
    """Private feedback export selects its fixed volume subtree and ID."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    (volume_root / "spool").mkdir(parents=True)
    (stage / "stale.txt").write_text("stale\n", encoding="utf-8")
    feedback = volume_root / "runtime" / "spool" / "private-feedback"
    feedback.mkdir(parents=True)
    (feedback / "feedback.json").write_text("feedback\n", encoding="utf-8")
    (volume_root / "spool" / "other.txt").write_text("other\n", encoding="utf-8")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    common = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
        f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
        f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
        "AGENT_CANON_IMAGE_REF=image; "
    )
    exported = subprocess.run(
        [
            "bash",
            "-c",
            common
            + f"_agent_canon_volume_copy export private-feedback {str(stage)!r} private-feedback",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert exported.returncode == 0, exported.stderr
    assert not (stage / "stale.txt").exists()
    assert (stage / "feedback.json").read_text(encoding="utf-8") == "feedback\n"
    assert not (stage / "other.txt").exists()
    assert (
        '_agent_canon_volume_copy export private-feedback "$spool" private-feedback'
        in ADAPTER.read_text(encoding="utf-8")
    )
    invalid = subprocess.run(
        [
            "bash",
            "-c",
            common
            + f"_agent_canon_volume_copy export private-feedback {str(stage)!r} bad/id",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert invalid.returncode == 2
    assert json.loads(invalid.stderr)["code"] == "volume_copy_invalid"


def test_private_feedback_volume_copy_fails_if_initialized_spool_is_absent(
    tmp_path: Path,
) -> None:
    """An absent canonical spool is a copy failure, not an empty fallback."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (stage / "stale.txt").write_text("stale\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    command = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
        f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
        f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
        "AGENT_CANON_IMAGE_REF=image; "
        f"_agent_canon_volume_copy export private-feedback {str(stage)!r} private-feedback"
    )
    result = subprocess.run(
        ["bash", "-c", command],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "volume_copy_failed"
    assert (stage / "stale.txt").read_text(encoding="utf-8") == "stale\n"


def test_private_feedback_volume_clear_requires_the_exported_tree(
    tmp_path: Path,
) -> None:
    """A readback receipt clears only the exact private-feedback snapshot."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    control.mkdir()
    runtime.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    feedback = volume_root / "runtime" / "spool" / "private-feedback"
    feedback.mkdir(parents=True)
    (feedback / "feedback.json").write_text("acknowledged\n", encoding="utf-8")
    (feedback / "sync-request.json").write_text("request\n", encoding="utf-8")
    eval_spool_neighbor = volume_root / "spool" / "private-feedback"
    eval_spool_neighbor.mkdir(parents=True)
    (eval_spool_neighbor / "retained-eval.txt").write_text(
        "different owner\n", encoding="utf-8"
    )
    snapshot = tmp_path / "published-feedback"
    shutil.copytree(feedback, snapshot)
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )

    def clear() -> subprocess.CompletedProcess[str]:
        command = (
            f"source {str(ADAPTER)!r}; "
            f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
            f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
            f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
            f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
            f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
            f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
            "AGENT_CANON_IMAGE_REF=image; "
            f"_agent_canon_volume_copy clear private-feedback {str(snapshot)!r} private-feedback"
        )
        return subprocess.run(
            ["bash", "-c", command],
            check=False,
            capture_output=True,
            text=True,
            env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
        )

    (feedback / "newer.txt").write_text(
        "not in acknowledged snapshot\n", encoding="utf-8"
    )
    mismatch = clear()
    assert mismatch.returncode == 2
    assert feedback.is_dir()
    assert (feedback / "newer.txt").is_file()
    (feedback / "newer.txt").unlink()

    result = clear()
    assert result.returncode == 0, result.stderr
    assert feedback.is_dir()
    assert list(feedback.iterdir()) == []
    assert (eval_spool_neighbor / "retained-eval.txt").is_file()


def test_eval_volume_clear_requires_the_exported_run(tmp_path: Path) -> None:
    """An eval ACK cannot delete a run whose volume bytes changed meanwhile."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    control.mkdir()
    runtime.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    (volume_root / "runtime").mkdir(parents=True)
    run_spool = volume_root / "spool" / "eval-run"
    run_spool.mkdir(parents=True)
    (run_spool / "collection.json").write_text("collected\n", encoding="utf-8")
    (run_spool / "sync-request.tsv").write_text("request\n", encoding="utf-8")
    neighboring_run = volume_root / "spool" / "other-run"
    neighboring_run.mkdir()
    (neighboring_run / "collection.json").write_text("other\n", encoding="utf-8")
    snapshot = tmp_path / "published-run"
    shutil.copytree(run_spool, snapshot)
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )

    def clear() -> subprocess.CompletedProcess[str]:
        command = (
            f"source {str(ADAPTER)!r}; "
            f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
            f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
            f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
            f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
            f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
            f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
            "AGENT_CANON_IMAGE_REF=image; "
            f"_agent_canon_volume_copy clear eval {str(snapshot)!r} eval-run"
        )
        return subprocess.run(
            ["bash", "-c", command],
            check=False,
            capture_output=True,
            text=True,
            env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
        )

    (run_spool / "newer.txt").write_text("not in acknowledged run\n", encoding="utf-8")
    mismatch = clear()
    assert mismatch.returncode == 2
    assert (run_spool / "newer.txt").is_file()
    (run_spool / "newer.txt").unlink()

    result = clear()
    assert result.returncode == 0, result.stderr
    assert not run_spool.exists()
    assert (neighboring_run / "collection.json").is_file()


def test_private_feedback_raw_without_payload_owner_retains_the_spool(
    tmp_path: Path,
) -> None:
    """Without an archive-owned payload route, the raw request remains pending."""
    remote = tmp_path / "archive.git"
    seed = tmp_path / "archive-seed"
    log_root = tmp_path / "agent-canon-log"
    git = shutil.which("git")
    assert git is not None

    def run_git(root: Path | None, *argv: str) -> subprocess.CompletedProcess[str]:
        command = [git, *(["-C", str(root)] if root is not None else []), *argv]
        return subprocess.run(command, check=True, capture_output=True, text=True)

    run_git(None, "init", "--bare", str(remote))
    run_git(None, "clone", str(remote), str(seed))
    run_git(seed, "config", "user.email", "raw-retention@example.invalid")
    run_git(seed, "config", "user.name", "raw-retention-fixture")
    (seed / "README.md").write_text("private archive fixture\n", encoding="utf-8")
    run_git(seed, "add", "README.md")
    run_git(seed, "commit", "-m", "initialize archive fixture")
    run_git(seed, "push", "origin", "HEAD:refs/heads/main")
    run_git(seed, "checkout", "-b", "logs/test-source")
    run_git(seed, "push", "origin", "HEAD:refs/heads/logs/test-source")
    run_git(None, "--git-dir", str(remote), "symbolic-ref", "HEAD", "refs/heads/main")

    volume_spool = tmp_path / "volume" / "runtime" / "spool" / "private-feedback"
    (volume_spool / "raw/topic").mkdir(parents=True)
    payload = b"do not lose raw bytes"
    (volume_spool / "raw/topic/payload.bin").write_bytes(payload)
    request = {
        "execution_plane": "agentcanon_tool_container",
        "operation": "sync",
        "requested_at": "2026-10-09T00:00:00Z",
        "schema": "agent-canon.private-feedback-sync-request.v1",
        "source_commit": "unknown",
    }
    (volume_spool / "sync-request.json").write_text(
        json.dumps(request, sort_keys=True, separators=(",", ":")) + "\n",
        encoding="utf-8",
    )
    host_runtime = tmp_path / ".runtime" / "container-state"
    host_spool = host_runtime / "spool" / "private-feedback"
    script = f"""
source {str(ADAPTER)!r}
_agent_canon_private_feedback_identity() {{
  if [[ "$3" == source ]]; then printf 'source-id\\tlogs/test-source\\n';
  else printf '%s\\n' "$2"; fi
}}
_agent_canon_volume_copy() {{
  [[ "$1" == export ]] || return 99
  mkdir -p -- "$3"
  cp -a -- {str(volume_spool)!r}/. "$3/"
}}
AGENT_CANON_STATE_ROOT={str(host_runtime)!r}
AGENT_CANON_REPOSITORY_ROOT={str(tmp_path / "agent-canon-source")!r}
AGENT_CANON_SOURCE_REPOSITORY_REMOTE=file:///source.git
AGENT_CANON_LOG_REMOTE={str(remote)!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(log_root)!r}
_agent_canon_private_feedback_sync resident
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == 2
    assert '"code":"private_feedback_annex_required"' in result.stderr
    assert (volume_spool / "raw/topic/payload.bin").read_bytes() == payload
    assert (volume_spool / "sync-request.json").is_file()
    assert (host_spool / "raw/topic/payload.bin").read_bytes() == payload
    assert (log_root / ".git").is_dir()
    assert (
        run_git(log_root, "branch", "--show-current").stdout.strip()
        == "logs/test-source"
    )
    assert run_git(log_root, "status", "--porcelain").stdout == ""
    remote_payload = subprocess.run(
        [
            git,
            "--git-dir",
            str(remote),
            "show",
            "logs/test-source:raw/topic/payload.bin",
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert remote_payload.returncode != 0


def test_volume_copy_lists_only_explicit_eval_sync_requests(tmp_path: Path) -> None:
    """Automatic retry enumerates requests, not every collected eval bundle."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    control.mkdir()
    runtime.mkdir()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    pending = volume_root / "spool" / "pending-run"
    pending.mkdir(parents=True)
    (pending / "collection.json").write_text("collected\n", encoding="utf-8")
    (pending / "sync-request.tsv").write_text("requested\n", encoding="utf-8")
    unrequested = volume_root / "spool" / "unrequested-run"
    unrequested.mkdir(parents=True)
    (unrequested / "collection.json").write_text("collected\n", encoding="utf-8")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    command = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}; "
        f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
        f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
        "AGENT_CANON_IMAGE_REF=image; "
        "_agent_canon_volume_copy list eval ''"
    )
    result = subprocess.run(
        ["bash", "-c", command],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout.splitlines() == ["pending-run"]


def test_eval_archive_deferral_retains_bundle_for_retry_until_archive_ack(
    tmp_path: Path,
) -> None:
    """A missing target preserves the run; registered retry cleans it after ACK."""
    install = tmp_path / "agent-canon"
    runtime = tmp_path / "container-state"
    private_log = tmp_path / "agent-canon-log"
    install.mkdir()
    runtime.mkdir()
    (runtime / "mounts.tsv").write_text("", encoding="utf-8")
    spool = runtime / "spool" / "eval-run"
    spool.mkdir(parents=True)
    request = spool / "sync-request.tsv"
    request_contents = (
        "schema\tagent-canon.eval-sync-request.v1\n"
        "operation\tsync\n"
        "execution-plane\tagentcanon_tool_container\n"
        "run-id\teval-run\n"
        "target-digest\tmissing-target\n"
        "source-root\t/targets/missing-target\n"
    )
    request.write_text(request_contents, encoding="utf-8")
    result = subprocess.run(
        [
            "bash",
            "-c",
            f"source {str(ADAPTER)!r}; "
            f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
            f"AGENT_CANON_RUNTIME_ROOT={str(tmp_path / '.runtime')!r}; "
            f"AGENT_CANON_REPOSITORY_ROOT={str(install)!r}; "
            f"AGENT_CANON_PRIVATE_LOG_ROOT={str(private_log)!r}; "
            "_agent_canon_archive_eval_sync eval-run",
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 75
    assert '"status":"warning"' in result.stderr
    assert request.read_text(encoding="utf-8") == request_contents
    assert (spool / "sync-request.tsv").is_file()

    target = tmp_path / "project"
    target.mkdir()
    archive_cli = tmp_path / "archive-cli"
    archive_cli.write_text(
        "#!/bin/sh\n"
        'if [ "${1:-}" = "--version" ]; then exit 0; fi\n'
        'printf "%s\\n" "$*" > "$AGENT_CANON_TEST_ARCHIVE_CALL"\n',
        encoding="utf-8",
    )
    archive_cli.chmod(0o700)
    archive_call = tmp_path / "archive-call.txt"
    (runtime / "mounts.tsv").write_text(
        f"target\tmissing-target\t{target}\t/targets/missing-target\tread-only\n",
        encoding="utf-8",
    )
    retry_command = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(tmp_path / '.runtime')!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(install)!r}; "
        f"AGENT_CANON_PRIVATE_LOG_ROOT={str(private_log)!r}; "
        f"AGENT_CANON_NATIVE_BIN={str(archive_cli)!r}; "
        f"AGENT_CANON_TEST_ARCHIVE_CALL={str(archive_call)!r}; "
        "export AGENT_CANON_NATIVE_BIN AGENT_CANON_TEST_ARCHIVE_CALL; "
        "_agent_canon_volume_copy() { "
        'case "$1:$2" in import:private-log|clear:eval) return 0 ;; *) return 99 ;; esac; }; '
        "_agent_canon_archive_eval_sync eval-run"
    )
    retry = subprocess.run(
        ["bash", "-c", retry_command],
        check=False,
        capture_output=True,
        text=True,
    )
    assert retry.returncode == 0, retry.stderr
    assert "archive-eval" in archive_call.read_text(encoding="utf-8")
    assert "eval-run" in archive_call.read_text(encoding="utf-8")
    assert not spool.exists()
    (runtime / "mounts.tsv").write_text("", encoding="utf-8")


def test_codex_volume_copy_rejects_unexpected_symlink_target(tmp_path: Path) -> None:
    """Codex export accepts only managed links into the live .codex tree."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    fake_install = tmp_path / "fake-install"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (fake_install / ".codex").mkdir(parents=True)
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    codex_home = volume_root / "codex-home"
    codex_home.mkdir(parents=True)
    (codex_home / "unexpected").symlink_to(tmp_path / "outside")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            "bash",
            "-c",
            (
                f"source {str(ADAPTER)!r}; "
                f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
                f"AGENT_CANON_REPOSITORY_ROOT={str(fake_install)!r}; "
                f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
                f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
                f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
                f"AGENT_CANON_IMAGE_REF=image; "
                f"_agent_canon_volume_copy export codex-home {str(stage)!r}"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "volume_copy_failed"


def test_codex_volume_copy_roundtrips_managed_symlink(tmp_path: Path) -> None:
    """Managed Codex links retain their target and mode through both copies."""
    control = tmp_path / "control"
    runtime = tmp_path / "runtime"
    stage = tmp_path / "stage"
    fake_install = tmp_path / "fake-install"
    control.mkdir()
    runtime.mkdir()
    stage.mkdir()
    (fake_install / ".codex").mkdir(parents=True)
    (fake_install / ".codex" / "config.toml").write_text("config\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    codex_home = volume_root / "codex-home"
    codex_home.mkdir(parents=True)
    (codex_home / "config.toml").symlink_to(fake_install / ".codex" / "config.toml")
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {},
                "volumes": {
                    volume_name: {
                        "Name": volume_name,
                        "Labels": {},
                        "Mountpoint": str(volume_root),
                    }
                },
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    common = (
        f"source {str(ADAPTER)!r}; "
        f"AGENT_CANON_DOCKER_CMD={str(ROOT / 'tests/bootstrap/fake_docker.py')!r}; "
        f"AGENT_CANON_REPOSITORY_ROOT={str(fake_install)!r}; "
        f"AGENT_CANON_CONTROL_ROOT={str(control)!r}; "
        f"AGENT_CANON_STATE_VOLUME_NAME={volume_name!r}; "
        f"AGENT_CANON_STATE_ROOT={str(runtime)!r}; "
        f"AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}; "
        "AGENT_CANON_IMAGE_REF=image; "
    )
    exported = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy export codex-home {str(stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert exported.returncode == 0, exported.stderr
    assert (stage / "config.toml").is_symlink()
    assert (stage / "config.toml").resolve() == (
        fake_install / ".codex" / "config.toml"
    ).resolve()
    imported = subprocess.run(
        [
            "bash",
            "-c",
            common + f"_agent_canon_volume_copy import codex-home {str(stage)!r}",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(state_path)},
    )
    assert imported.returncode == 0, imported.stderr
    assert (codex_home / "config.toml").is_symlink()
    assert (codex_home / "config.toml").resolve() == (
        fake_install / ".codex" / "config.toml"
    ).resolve()


@pytest.mark.skipif(
    shutil.which("docker") is None
    or os.environ.get("AGENT_CANON_RUN_REAL_UPDATE_TESTS") != "1",
    reason="opt-in real Docker forced-update acceptance",
)
def test_real_docker_forced_updates_retain_previous_images(tmp_path: Path) -> None:
    """Run the same image/tag/rollback contract against the configured daemon."""
    docker = shutil.which("docker")
    assert docker is not None
    daemon = subprocess.run(
        [docker, "info"], check=False, capture_output=True, text=True, timeout=15
    )
    if daemon.returncode != 0:
        pytest.skip("Docker daemon is unavailable")
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "agent-canon"
    home.mkdir()
    control.mkdir()
    create_source_checkout(repository)
    environment = {**os.environ, "HOME": str(home), "AGENT_CANON_DOCKER": docker}
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
    ]
    runtime = repository / ".runtime"
    retained_images: dict[str, str] = {}

    def run(operation: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [*common, operation],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=300,
        )

    def active_id() -> str:
        return next(
            line.split("\t", 1)[1]
            for line in (runtime / "host-state" / "active-image.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
            if line.startswith("image-id\t")
        )

    def plan_value(key: str) -> str:
        return next(
            line.split("\t", 1)[1]
            for line in (runtime / "container-state" / "rollback-plan.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
            if line.startswith(key + "\t")
        )

    try:
        installed = run("install")
        assert installed.returncode == 0, installed.stderr
        image_a = active_id()
        first = run("update")
        assert first.returncode == 0, first.stderr
        assert not first.stderr
        image_b = active_id()
        retained_images[plan_value("image-ref")] = plan_value("image-id")
        assert image_b != image_a
        assert image_a in retained_images.values()
        second = run("update")
        assert second.returncode == 0, second.stderr
        assert not second.stderr
        image_c = active_id()
        retained_images[plan_value("image-ref")] = plan_value("image-id")
        assert image_c not in {image_a, image_b}
        assert image_b in retained_images.values()
        for image_ref, image_id in retained_images.items():
            inspected = subprocess.run(
                [docker, "image", "inspect", "--format", "{{.Id}}", image_ref],
                check=False,
                capture_output=True,
                text=True,
                timeout=30,
            )
            assert inspected.returncode == 0, inspected.stderr
            assert inspected.stdout.strip() == image_id
        rolled_back = run("rollback")
        assert rolled_back.returncode == 0, rolled_back.stderr
        assert not rolled_back.stderr
        assert active_id() == image_b
        rollback_again = run("rollback")
        assert rollback_again.returncode == 0, rollback_again.stderr
        assert not rollback_again.stderr
        assert active_id() == image_c
    finally:
        run("uninstall")
        for image_ref in retained_images:
            subprocess.run(
                [docker, "image", "rm", image_ref], check=False, capture_output=True
            )
        for image_id in retained_images.values():
            subprocess.run(
                [docker, "image", "rm", image_id], check=False, capture_output=True
            )


def test_source_sync_state_is_mounted_read_only_into_the_resident() -> None:
    """The host mounts one source-sync directory into the resident."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert (
        "AGENT_CANON_SOURCE_SYNC_DESTINATION=/var/lib/agent-canon/source-sync" in text
    )
    assert "_agent_canon_volume_copy import source-sync" not in text
    assert "_agent_canon_volume_copy import mount-registry" in text
    assert 'mount-registry) destination="$root/mount-registry.toml"' in text
    assert "dst=$AGENT_CANON_SOURCE_SYNC_DESTINATION,readonly" in text
    assert "_agent_canon_ensure_source_sync_state" in text
    assert "container-state/source-sync.json" not in text


def test_install_target_pruning_removes_only_stale_derived_rows(tmp_path: Path) -> None:
    """Convergence drops missing/file/symlink targets and preserves valid rows."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    state_root.mkdir(parents=True)
    valid = tmp_path / "valid"
    valid.mkdir()
    regular_file = tmp_path / "file"
    regular_file.write_text("not a target directory\n", encoding="utf-8")
    symlink = tmp_path / "symlink"
    symlink.symlink_to(valid, target_is_directory=True)
    missing = tmp_path / "missing"

    def digest(path: Path) -> str:
        return hashlib.sha256(str(path).encode("utf-8")).hexdigest()

    manifest = state_root / "mounts.tsv"
    manifest.write_text(
        "\n".join(
            (
                f"target\t{digest(missing)}\t{missing}\t/targets/{digest(missing)}\tread-only",
                f"target\t{digest(regular_file)}\t{regular_file}\t/targets/{digest(regular_file)}\tread-only",
                f"target\t{digest(symlink)}\t{symlink}\t/targets/{digest(symlink)}\tread-only",
                f"target\t{digest(valid)}\t{valid}\t/targets/{digest(valid)}\tread-only",
                "invalid\trow",
            )
        )
        + "\n",
        encoding="utf-8",
    )
    script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
_agent_canon_prune_stale_target_manifest
printf '%s\\n' "$AGENT_CANON_TARGET_PRUNE_DIGESTS"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 0, completed.stderr
    assert completed.stdout.strip() == ",".join(
        (digest(missing), digest(regular_file), digest(symlink))
    )
    assert manifest.read_text(encoding="utf-8") == (
        f"target\t{digest(valid)}\t{valid}\t/targets/{digest(valid)}\tread-only\n"
        "invalid\trow\n"
    )


def test_sync_uses_forced_main_checkout_without_candidate_admission() -> None:
    """Install and sync share one forced-main source transition."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert 'git -C "$install_root" fetch origin main' in text
    assert 'git -C "$install_root" checkout --force -B main FETCH_HEAD' in text
    assert '_agent_canon_advance_source "$install_root"' in text
    assert '_agent_canon_advance_source "$AGENT_CANON_REPOSITORY_ROOT"' in text
    assert text.count("fetch origin main") == 1
    assert text.count("checkout --force -B main FETCH_HEAD") == 1
    assert "source-staging" not in text
    assert 'git clone --no-hardlinks "$install_root"' not in text
    assert 'git -C "$install_root" merge --ff-only' not in text
    assert "_agent_canon_with_source_sync_lock" not in text
    assert "_agent_canon_sync_request_metadata" not in text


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
_agent_canon_with_replacement_lock() {{ "$@"; }}
_agent_canon_image_reference() {{ AGENT_CANON_IMAGE_REF=ghcr.io/example/agent-canon:fixed; }}
_agent_canon_image() {{ AGENT_CANON_IMAGE_REF=ghcr.io/example/agent-canon:fixed; return 0; }}
_agent_canon_replace_resident_locked() {{ return 0; }}
_agent_canon_scheduler_locked() {{ return 0; }}
_agent_canon_use_active_image() {{ return 0; }}
_agent_canon_ensure_container() {{ printf 'fixture-container'; }}
_agent_canon_init_state_volume() {{ return 0; }}
_agent_canon_volume_copy() {{ return 0; }}
_agent_canon_private_feedback_sync() {{ return 0; }}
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


def test_source_sync_state_is_a_read_only_directory_mount() -> None:
    """The source-sync directory remains visible after atomic nested-file replace."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert (
        "AGENT_CANON_SOURCE_SYNC_DESTINATION=/var/lib/agent-canon/source-sync" in text
    )
    assert "AGENT_CANON_RUNTIME_ROOT/source-sync/source-sync.json" in text
    assert (
        "type=bind,src=$AGENT_CANON_RUNTIME_ROOT/source-sync,dst=$AGENT_CANON_SOURCE_SYNC_DESTINATION,readonly"
        in text
    )
    assert "_agent_canon_volume_copy import source-sync" not in text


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


def test_fake_resident_reads_root_owned_source_sync_bind_as_configured_user(
    tmp_path: Path,
) -> None:
    """A root-owned bind remains readable by the resident's configured user."""
    source_sync = tmp_path / "source-sync"
    source_sync.mkdir()
    state = source_sync / "source-sync.json"
    state.write_text('{"status":"success"}\n', encoding="utf-8")
    source_sync.chmod(0o755)
    state.chmod(0o644)
    docker_state = tmp_path / "docker-state.json"
    docker_state.write_text(
        json.dumps(
            {
                "images": {},
                "containers": {
                    "resident": {
                        "Id": "container-1",
                        "Config": {"User": "1000:1000"},
                        "Mounts": [
                            {
                                "Type": "bind",
                                "Source": str(source_sync),
                                "Destination": "/var/lib/agent-canon/source-sync",
                                "RW": False,
                                "Mode": "ro",
                                "OwnerUID": 0,
                                "OwnerGID": 0,
                            }
                        ],
                    }
                },
                "volumes": {},
                "next": 1,
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            str(ROOT / "tests/bootstrap/fake_docker.py"),
            "exec",
            "--workdir",
            "/",
            "resident",
            "cat",
            "/var/lib/agent-canon/source-sync/source-sync.json",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "FAKE_DOCKER_STATE": str(docker_state)},
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout == '{"status":"success"}\n'


def test_target_mount_manifest_is_strict_and_reused_on_create() -> None:
    """Target mounts are emitted as allowlisted TSV and applied by host Docker."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "mounts.tsv" in text
    assert (
        'target_mount_args+=(--mount "type=bind,src=$target_source,dst=$target_destination,readonly")'
        in text
    )
    assert "target mount destination or mode is invalid" in text


def test_structured_exec_target_digest_is_shell_validated_before_container_handoff() -> (
    None
):
    """Structured requests carry a typed digest; the shell never parses JSON."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "_agent_canon_extract_exec_target_digest" in text
    assert "--target-digest" in text
    assert "AGENT_CANON_STATE_ROOT/mounts.tsv" in text
    assert "AGENT_CANON_TARGET_DIGEST=$digest" in text
    route = text.split("_agent_canon_exec_tool_route_locked() {", 1)[1].split(
        "\n}\n", 1
    )[0]
    assert "_agent_canon_extract_exec_target_digest" in route
    assert '" ${command_args[*]} " == *" --request-json "*' not in text


def test_exec_child_request_json_does_not_switch_to_structured_mode(
    tmp_path: Path,
) -> None:
    """A child argv token after ``--`` remains a generic exec command."""
    script = (
        f'source "{ADAPTER}"\n'
        "command_args=(exec --root /tmp/target -- tool --request-json value)\n"
        "_agent_canon_exec_is_structured_request\n"
    )
    result = subprocess.run(
        ["bash", "-c", script],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 1


def test_exec_request_json_before_separator_uses_typed_digest(tmp_path: Path) -> None:
    """A pre-separator request option consumes its digest and preserves its value."""
    state_root = tmp_path / "state"
    target = tmp_path / "target"
    state_root.mkdir()
    target.mkdir()
    digest = "typed-target"
    (state_root / "mounts.tsv").write_text(
        f"target\t{digest}\t{target}\t/targets/{digest}\tread-only\n",
        encoding="utf-8",
    )
    script = (
        f'source "{ADAPTER}"\n'
        f'AGENT_CANON_STATE_ROOT="{state_root}"\n'
        "AGENT_CANON_DOCKER_CMD=true\n"
        f'command_args=(exec --request-json "quoted value" --target-digest={digest})\n'
        "_agent_canon_exec_is_structured_request\n"
        "_agent_canon_extract_exec_target_digest\n"
        'printf "%s\\n" "$AGENT_CANON_TARGET_DIGEST" "${command_args[*]}"\n'
    )
    result = subprocess.run(
        ["bash", "-c", script],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr
    assert result.stdout.splitlines() == [
        digest,
        f"exec --request-json quoted value --target-digest {digest}",
    ]


def test_private_log_source_is_read_back_from_the_owned_mount() -> None:
    """Structured handoff uses the versioned private-log volume projection."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "_agent_canon_validate_private_log_mount" in text
    assert "AGENT_CANON_PRIVATE_LOG_ROOT=$AGENT_CANON_PRIVATE_LOG_DESTINATION" in text
    assert "_agent_canon_volume_copy import private-log" in text
    assert 'AGENT_CANON_PRIVATE_LOG_DESTINATION"' in text
    assert '"AGENT_CANON_PRIVATE_LOG_ROOT"' in (
        ROOT / "tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs"
    ).read_text(encoding="utf-8")


def test_uninstall_preserves_foreign_links_and_restores_owned_config() -> None:
    """Uninstall scopes symlink removal by exact AgentCanon source prefixes."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "_agent_canon_remove_global_links" in text
    assert 'ln -s -- "$skill_source_root" "$skills_link"' in text
    assert 'link="$home_root/.codex/agents/${source##*/}"' in text
    assert "cp --preserve=mode,timestamps" in text
    remove_section = text.split("_agent_canon_remove_global_links()", 1)[1].split(
        "_agent_canon_install_global_links()", 1
    )[0]
    assert 'for link in "$home_root/.agents/skills"/*' not in remove_section
    assert 'for link in "$home_root/.codex/agents"/*' not in remove_section


def test_container_controller_routes_non_docker_public_operations() -> None:
    """Documented non-Docker operations enter the resident Rust owner."""
    controller = (
        ROOT / "tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs"
    ).read_text(encoding="utf-8")
    for marker in (
        '"tool" => self.tool_run(&args)',
        '"template" => self.template_export(&args.options)',
        'Some("collect") => self.eval_collect(&args.options)',
        'Some("admit") => self.admit_task(&args.options)',
        '"gc" => self.gc(args.flags.contains("--dry-run"))',
        '"codex" => match args.options.get("--codex-operation")',
        'if args.operation == "source-identity"',
    ):
        assert marker in controller


def test_host_configuration_is_fixed_and_not_a_toml_parser() -> None:
    """Pre-container configuration stays in fixed shell constants."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "AGENT_CANON_CONTAINER_CPUS=2" in text
    assert "AGENT_CANON_RUNTIME_DESTINATION=" in text
    assert 'source "$AGENT_CANON_REPOSITORY_ROOT/bootstrap/' not in text


def test_container_create_maps_caller_without_fixed_user_policy() -> None:
    """Resident creation inherits the invoking host UID/GID without policy overrides."""
    text = ADAPTER.read_text(encoding="utf-8")
    create = text.split('"$AGENT_CANON_DOCKER_CMD" create', 1)[1].split(
        '"$AGENT_CANON_IMAGE_REF"', 1
    )[0]
    assert "_agent_canon_caller_user" in text
    assert "caller_uid=$(id -u)" in text
    assert "caller_gid=$(id -g)" in text
    assert "local caller_user" in text
    assert '--user "$caller_user"' in create
    assert "AGENT_CANON_FIXED_UID" not in text
    assert "AGENT_CANON_USER" not in text
    dockerfile = (ROOT / "bootstrap/container/image/Dockerfile").read_text(
        encoding="utf-8"
    )
    assert not any(
        line.lstrip().startswith("USER ") for line in dockerfile.splitlines()
    )


def test_help_does_not_require_python_or_docker(tmp_path: Path) -> None:
    """Help is a shell-only route and is usable before image installation."""
    python_sentinel = tmp_path / "python3"
    python_sentinel.write_text("#!/bin/sh\nexit 99\n", encoding="utf-8")
    python_sentinel.chmod(0o755)
    environment = {
        **os.environ,
        "PATH": f"{tmp_path}{os.pathsep}{os.environ.get('PATH', '')}",
    }
    completed = subprocess.run(
        [str(BOOTSTRAP), "--help"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert completed.returncode == 0
    assert "AgentCanon Python and Rust" in " ".join(completed.stdout.split())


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


def _resident_controller_mounts(repository: Path, control_root: Path) -> list[dict]:
    """Model the mounted source, resident runtime and readonly registry binds."""
    runtime = control_root / "runtime"
    for name in (
        "receipts",
        "generations",
        "tasks",
        "spool",
        "archive",
        "cache",
        "codex-home",
        "container-runtime",
        "container-state",
    ):
        (runtime / name).mkdir(parents=True, exist_ok=True, mode=0o700)
    (runtime / "lifecycle.lock").touch(mode=0o600, exist_ok=True)
    (control_root / "private-log").mkdir(mode=0o700, exist_ok=True)
    registry = runtime / "container-state" / "mounts.toml"
    registry.write_text(
        'schema = "agent-canon.mount-registry.v2"\n\n[targets]\n',
        encoding="utf-8",
    )
    registry.chmod(0o444)
    return [
        {
            "Type": "bind",
            "Source": str(runtime),
            "Destination": "/var/lib/agent-canon/runtime",
            "RW": True,
        },
        {
            "Type": "bind",
            "Source": str(control_root),
            "Destination": "/var/lib/agent-canon",
            "RW": True,
        },
        {
            "Type": "bind",
            "Source": str(repository.resolve()),
            "Destination": "/opt/agent-canon/source",
            "RW": False,
            "Mode": "ro",
        },
        {
            "Type": "bind",
            "Source": str(registry),
            "Destination": "/var/lib/agent-canon/mount-registry.toml",
            "RW": False,
            "Mode": "ro",
        },
    ]


def _gc_fixture(
    tmp_path: Path,
    *,
    runtime: bool = True,
    active: tuple[str, str] | None = None,
    rollback: tuple[str, str] | None = None,
) -> tuple[dict, dict, Path, Path, Path, Path, str, dict[str, str]]:
    """Build a small Docker/runtime fixture for host GC contract tests."""
    control = tmp_path / "control"
    control.mkdir()
    # The host runtime is control-owned even when the install source is elsewhere.
    repository = tmp_path / "repository"
    subprocess.run(["git", "init", "-q", str(repository)], check=True)
    subprocess.run(
        [
            "git",
            "-C",
            str(repository),
            "-c",
            "user.name=AgentCanon Test",
            "-c",
            "user.email=agent-canon-test@example.invalid",
            "commit",
            "--allow-empty",
            "-qm",
            "fixture",
        ],
        check=True,
    )
    manifest = repository / "bootstrap" / "host" / "manifest.toml"
    manifest.parent.mkdir(parents=True)
    shutil.copyfile(ROOT / "bootstrap/host/manifest.toml", manifest)
    runtime_root = control / ".runtime"
    if runtime:
        (runtime_root / "host-state").mkdir(parents=True)
        (runtime_root / "container-state").mkdir()
        (runtime_root / "host-state" / "replacement.lock").touch()
    # The resident has its own mounted control/runtime roots. Keep that Docker
    # state separate from the host runtime so dry-run GC can prove it leaves the
    # host runtime absent or byte-identical.
    resident_root = tmp_path / "resident-volume"
    resident_mounts = _resident_controller_mounts(repository, resident_root)
    digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    container_name = f"agent-canon-tools-{digest[:16]}"
    owned = {
        "io.agent-canon.runtime": "shared-v1",
        "io.agent-canon.control-root-digest": digest,
    }
    foreign = {
        "io.agent-canon.runtime": "shared-v1",
        "io.agent-canon.control-root-digest": "foreign-control",
    }

    def image(image_id: str, labels: dict[str, str]) -> dict:
        return {"Id": image_id, "Config": {"Labels": labels}}

    def container(container_id: str, image_ref: str, labels: dict[str, str]) -> dict:
        return {
            "Id": container_id,
            "Name": "/unused",
            "Config": {"Image": image_ref, "Labels": labels},
            "State": {"Running": False, "Health": {"Status": "healthy"}},
            "Mounts": [],
        }

    live_ref = "agent-canon-tools:live"
    stale_ref = "agent-canon-tools:stale"
    foreign_ref = "foreign-tools:keep"
    live_id = "sha256:" + "1" * 64
    stale_id = "sha256:" + "2" * 64
    foreign_id = "sha256:" + "3" * 64
    images = {
        live_ref: image(live_id, owned),
        stale_ref: image(stale_id, owned),
        foreign_ref: image(foreign_id, foreign),
    }
    containers = {
        container_name: container("container-live", live_ref, owned),
        "agent-canon-tools-stale": container("container-stale", stale_ref, owned),
        "foreign-resident": container("container-foreign", foreign_ref, foreign),
    }
    containers[container_name]["Name"] = "/" + container_name
    # The host entrypoint now discovers an existing resident's authoritative
    # runtime through the bind-mounted mount registry before GC/update work.
    # Model that protocol boundary instead of relying on the old empty mount list.
    containers[container_name]["Mounts"] = resident_mounts
    containers["agent-canon-tools-stale"]["Name"] = "/agent-canon-tools-stale"
    containers["foreign-resident"]["Name"] = "/foreign-resident"
    state = {"images": images, "containers": containers, "next": 1}
    state_path = tmp_path / "docker-state.json"
    state_path.write_text(json.dumps(state), encoding="utf-8")
    if active is not None:
        active_ref, active_id = active
        (runtime_root / "host-state" / "active-image.tsv").write_text(
            "schema\tagent-canon.active-image.v1\n"
            f"image-ref\t{active_ref}\nimage-id\t{active_id}\n",
            encoding="utf-8",
        )
    if rollback is not None:
        rollback_ref, rollback_id = rollback
        (runtime_root / "container-state" / "rollback-plan.tsv").write_text(
            "schema\tagent-canon.rollback-plan.v1\n"
            f"image-id\t{rollback_id}\nimage-ref\t{rollback_ref}\n",
            encoding="utf-8",
        )
    calls_path = tmp_path / "docker.calls"
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    environment = {
        **os.environ,
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(state_path),
        "FAKE_DOCKER_CALLS": str(calls_path),
    }
    return (
        state,
        owned,
        repository,
        control,
        runtime_root,
        state_path,
        container_name,
        environment,
    )


def _run_gc(
    repository: Path,
    control: Path,
    environment: dict[str, str],
    *,
    dry_run: bool = False,
) -> subprocess.CompletedProcess[str]:
    """Run the public GC route against the fixture Docker executable."""
    command = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(control),
        "gc",
    ]
    if dry_run:
        command.append("--dry-run")
    return subprocess.run(
        command, check=False, capture_output=True, text=True, env=environment
    )


def _run_gc_locked(
    repository: Path,
    control: Path,
    runtime: Path,
    environment: dict[str, str],
) -> subprocess.CompletedProcess[str]:
    """Run the host GC owner with an isolated runtime root."""
    script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(control / "agent-canon-log")!r}
AGENT_CANON_DOCKER_CMD={str(ROOT / "tests/bootstrap/fake_docker.py")!r}
AGENT_CANON_IMAGE_REF=agent-canon-tools:live
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_STATE_ROOT AGENT_CANON_PRIVATE_LOG_ROOT AGENT_CANON_DOCKER_CMD
export AGENT_CANON_IMAGE_REF
_agent_canon_gc_locked 1
"""
    return subprocess.run(
        ["bash", "-c", script],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )


def test_gc_dry_run_does_not_create_or_chmod_runtime_files(tmp_path: Path) -> None:
    """A preview is immutable, including when the runtime is absent."""
    _state, _owned, repository, control, runtime, state_path, _name, environment = (
        _gc_fixture(tmp_path, runtime=False)
    )
    completed = _run_gc(repository, control, environment, dry_run=True)
    assert completed.returncode == 0, completed.stderr
    assert json.loads(completed.stdout)["code"] == "gc_plan"
    assert not runtime.exists()
    assert json.loads(state_path.read_text(encoding="utf-8"))["containers"]


def test_gc_keeps_live_resident_over_stale_persisted_container_id(
    tmp_path: Path,
) -> None:
    """The live named resident wins over a stale persisted container ID."""
    state, _owned, repository, control, runtime, state_path, name, environment = (
        _gc_fixture(tmp_path)
    )
    (runtime / "container-state" / "state.json").write_text(
        json.dumps({"container_id": "container-stale"}), encoding="utf-8"
    )
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert result["containers"][name]["Id"] == state["containers"][name]["Id"]
    assert "agent-canon-tools-stale" not in result["containers"]


def test_gc_keeps_live_resident_untagged_image_by_immutable_id(
    tmp_path: Path,
) -> None:
    """A live image without a tag remains protected by its immutable ID."""
    state, _owned, repository, control, runtime, state_path, name, environment = (
        _gc_fixture(tmp_path)
    )
    live_ref = state["containers"][name]["Config"]["Image"]
    live_image = state["images"].pop(live_ref)
    live_id = live_image["Id"]
    state["images"][f"untagged:{live_id}"] = live_image
    state["containers"][name]["Config"]["Image"] = live_id
    state_path.write_text(json.dumps(state), encoding="utf-8")
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert f"untagged:{live_id}" in result["images"]


def test_gc_keeps_shared_active_and_rollback_image_id(tmp_path: Path) -> None:
    """Shared active/rollback identity is retained once by exact image ID."""
    shared_id = "sha256:" + "4" * 64
    active_ref = "agent-canon-tools:active"
    rollback_ref = "agent-canon-tools:rollback"
    state, owned, repository, control, runtime, state_path, _name, environment = (
        _gc_fixture(
            tmp_path,
            active=(active_ref, shared_id),
            rollback=(rollback_ref, shared_id),
        )
    )
    state["images"][active_ref] = {
        "Id": shared_id,
        "Config": {"Labels": owned},
    }
    state["images"][rollback_ref] = {
        "Id": shared_id,
        "Config": {"Labels": owned},
    }
    state_path.write_text(json.dumps(state), encoding="utf-8")
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert result["images"][active_ref]["Id"] == shared_id
    assert result["images"][rollback_ref]["Id"] == shared_id
    assert "agent-canon-tools:stale" not in result["images"]


def test_gc_removes_only_exact_stale_owned_resources(tmp_path: Path) -> None:
    """Stale owned IDs and tag references are the only Docker removals."""
    _state, _owned, repository, control, runtime, state_path, _name, environment = (
        _gc_fixture(tmp_path)
    )
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert "agent-canon-tools:stale" not in result["images"]
    assert "agent-canon-tools-stale" not in result["containers"]


def test_gc_preserves_foreign_resources(tmp_path: Path) -> None:
    """Foreign control-root labels are outside the cleanup set."""
    _state, _owned, repository, control, runtime, state_path, _name, environment = (
        _gc_fixture(tmp_path)
    )
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert "foreign-tools:keep" in result["images"]
    assert "foreign-resident" in result["containers"]


def test_gc_invokes_container_state_gc_and_combines_receipt(tmp_path: Path) -> None:
    """Host Docker cleanup retains the resident controller state transition."""
    _state, _owned, repository, control, runtime, _state_path, _name, environment = (
        _gc_fixture(tmp_path)
    )
    completed = _run_gc(repository, control, environment)
    assert completed.returncode == 0, completed.stderr
    receipt = json.loads(completed.stdout)
    assert receipt["details"]["state"]["code"] == "gc_complete"
    calls = (tmp_path / "docker.calls").read_text(encoding="utf-8")
    assert "exec" in calls and "gc" in calls


@pytest.mark.parametrize("expired_target", [False, True])
def test_gc_dry_run_keeps_resident_rollback_preview_read_only(
    tmp_path: Path, expired_target: bool
) -> None:
    """A resident rollback preview does not copy or clear host mounts."""
    state, owned, repository, control, runtime, state_path, name, environment = (
        _gc_fixture(
            tmp_path,
            rollback=("agent-canon-tools:rollback", "sha256:" + "4" * 64),
        )
    )
    digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{digest}"
    volume_root = tmp_path / f".fake-volume-{volume_name}"
    volume_root.mkdir()
    resident_mounts = _resident_controller_mounts(repository, volume_root)
    resident_mounts[1] = {
        "Type": "volume",
        "Name": volume_name,
        "Source": str(volume_root),
        "Destination": "/var/lib/agent-canon",
        "RW": True,
    }
    state["volumes"] = {
        volume_name: {
            "Name": volume_name,
            "Labels": owned,
            "Mountpoint": str(volume_root),
            "UID": 1000,
            "GID": 1000,
            "Mode": "0700",
        }
    }
    state["containers"][name]["Config"]["User"] = "1000:1000"
    state["containers"][name]["Mounts"] = resident_mounts
    state_path.write_text(json.dumps(state), encoding="utf-8")
    if expired_target:
        plan = runtime / "container-state" / "rollback-plan.tsv"
        plan.write_text(
            plan.read_text()
            + f"mount\tmount\t{tmp_path / 'deleted-target'}\t/targets/deleted\ttrue\n"
        )
    runtime_before = {
        path.relative_to(runtime): path.read_bytes()
        for path in runtime.rglob("*")
        if path.is_file()
    }
    volume_before = {
        path.relative_to(volume_root): path.read_bytes()
        for path in volume_root.rglob("*")
        if path.is_file() and "receipts" not in path.relative_to(volume_root).parts
    }
    receipt_files_before = set((volume_root / "runtime" / "receipts").glob("*.json"))

    completed = _run_gc_locked(repository, control, runtime, environment)

    assert completed.returncode == 0, completed.stderr
    assert json.loads(completed.stdout)["code"] == "gc_plan"
    assert {
        path.relative_to(runtime): path.read_bytes()
        for path in runtime.rglob("*")
        if path.is_file()
    } == runtime_before
    assert not any(
        line.startswith("run ")
        for line in (tmp_path / "docker.calls").read_text(encoding="utf-8").splitlines()
    )
    assert not any(
        "clear" in line
        for line in (tmp_path / "docker.calls").read_text(encoding="utf-8").splitlines()
    )
    assert {
        path.relative_to(volume_root): path.read_bytes()
        for path in volume_root.rglob("*")
        if path.is_file() and "receipts" not in path.relative_to(volume_root).parts
    } == volume_before
    receipt_files_after = set((volume_root / "runtime" / "receipts").glob("*.json"))
    assert len(receipt_files_after - receipt_files_before) == 1
    assert receipt_files_before <= receipt_files_after


def test_container_exec_does_not_swallow_volume_copy_failure(tmp_path: Path) -> None:
    """A failed rollback mount copy prevents the later controller exec."""
    _state, _owned, _repository, control, runtime, _state_path, name, environment = (
        _gc_fixture(tmp_path)
    )
    rollback_mounts = runtime / "container-state" / "rollback-mounts.tsv"
    rollback_mounts.write_text(
        "target\tdigest\t/tmp/target\t/targets/digest\tread-only\n",
        encoding="utf-8",
    )
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_REPOSITORY_ROOT={str(ROOT)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_DOCKER_CMD={str(ROOT / "tests/bootstrap/fake_docker.py")!r}
AGENT_CANON_IMAGE_REF=agent-canon-tools:live
AGENT_CANON_STATE_VOLUME_NAME=
AGENT_CANON_ROLLBACK_MOUNTS_FILE={str(rollback_mounts)!r}
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_STATE_ROOT AGENT_CANON_DOCKER_CMD AGENT_CANON_IMAGE_REF
export AGENT_CANON_STATE_VOLUME_NAME AGENT_CANON_ROLLBACK_MOUNTS_FILE
_agent_canon_container_exec {name!r} python3 command
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""

    completed = subprocess.run(
        ["bash", "-c", script],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )

    assert completed.returncode == 2
    assert json.loads(completed.stderr)["code"] == "volume_copy_failed"
    calls = (tmp_path / "docker.calls").read_text(encoding="utf-8")
    assert "\nrun\t" in "\n" + calls
    assert "\nexec\t" not in "\n" + calls


@pytest.mark.parametrize(
    ("failed_kind", "attempted_kinds"),
    [
        ("mount-registry", ["mount-registry"]),
        ("host-mounts", ["mount-registry", "host-mounts"]),
        ("private-log", ["mount-registry", "host-mounts", "private-log"]),
    ],
)
def test_public_start_stops_when_existing_resident_host_input_import_fails(
    tmp_path: Path, failed_kind: str, attempted_kinds: list[str]
) -> None:
    """A failed lifecycle import must stop start before controller exec."""
    _state, _owned, repository, control, runtime, state_path, _name, environment = (
        _gc_fixture(tmp_path)
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "add", "origin", str(repository)],
        check=True,
    )
    state_root = runtime / "container-state"
    (state_root / "mounts.toml").write_text(
        'schema = "agent-canon.mount-registry.v2"\n', encoding="utf-8"
    )
    (state_root / "mounts.tsv").write_text("", encoding="utf-8")
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    volume_name = f"agent-canon-runtime-{control_digest}"
    volume_root = state_path.parent / f".fake-volume-{volume_name}"
    volume_root.mkdir()
    docker_state = json.loads(state_path.read_text(encoding="utf-8"))
    docker_state["volumes"] = {
        volume_name: {
            "Name": volume_name,
            "Labels": {
                "io.agent-canon.runtime": "shared-v1",
                "io.agent-canon.control-root-digest": control_digest,
                "io.agent-canon.state": "controller-v1",
            },
            "Mountpoint": str(volume_root),
        }
    }
    state_path.write_text(json.dumps(docker_state), encoding="utf-8")

    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    copy_log = tmp_path / "copy-kinds.log"
    wrapper = tmp_path / "docker-fail-selected-volume-import"
    wrapper.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"fake_docker={str(fake_docker)!r}\n"
        'original=("$@")\n'
        'if [[ "${1:-}: ${2:-}" == "run: --rm" ]]; then\n'
        "  direction= kind=\n"
        "  while (($#)); do\n"
        '    if [[ "$1" == --env && $# -ge 2 ]]; then\n'
        '      case "$2" in\n'
        "        AGENT_CANON_COPY_DIRECTION=*) direction=${2#*=} ;;\n"
        "        AGENT_CANON_COPY_KIND=*) kind=${2#*=} ;;\n"
        "      esac\n"
        "      shift 2\n"
        "    else\n"
        "      shift\n"
        "    fi\n"
        "  done\n"
        '  if [[ "$direction" == import ]]; then\n'
        f'    printf "%s\\n" "$kind" >> {str(copy_log)!r}\n'
        '    [[ "$kind" != "$AGENT_CANON_TEST_FAIL_KIND" ]] || exit 17\n'
        "  fi\n"
        "fi\n"
        'exec "$fake_docker" "${original[@]}"\n',
        encoding="utf-8",
    )
    wrapper.chmod(0o755)
    execution_environment = {
        **environment,
        "HOME": str(tmp_path),
        "AGENT_CANON_DOCKER": str(wrapper),
        "AGENT_CANON_TEST_FAIL_KIND": failed_kind,
    }
    script = f"""
source {str(ADAPTER)!r}
_agent_canon_validate_existing_container() {{ :; }}
bootstrap_host_entrypoint {str(repository)!r} \\
  --control-parent-root {str(control)!r} \\
  start
"""

    completed = subprocess.run(
        ["bash", "-c", script],
        check=False,
        capture_output=True,
        text=True,
        env=execution_environment,
    )

    assert completed.returncode == 2
    assert json.loads(completed.stderr.splitlines()[-1])["code"] == "volume_copy_failed"
    assert copy_log.read_text(encoding="utf-8").splitlines() == attempted_kinds
    assert "\nexec\t" not in "\n" + (tmp_path / "docker.calls").read_text(
        encoding="utf-8"
    )


def test_codex_home_import_failure_stops_before_private_feedback_sync(
    tmp_path: Path,
) -> None:
    """A successful later feedback sync cannot mask Codex import failure."""
    home = tmp_path / "home"
    control = tmp_path / "control"
    repository = tmp_path / "repository"
    project = tmp_path / "project"
    for path in (home, control, repository, project):
        path.mkdir()
    private_log = tmp_path / "agent-canon-log"
    private_log.mkdir()
    runtime = control / ".runtime"
    state_root = runtime / "container-state"
    feedback_called = tmp_path / "private-feedback-called"
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_DOCKER=/bin/true
AGENT_CANON_CODEX=/bin/true
export AGENT_CANON_DOCKER AGENT_CANON_CODEX HOME={str(home)!r}
_agent_canon_prepare_host_runtime() {{
  AGENT_CANON_STATE_ROOT={str(state_root)!r}
  AGENT_CANON_STATE_VOLUME_NAME=test-volume
  mkdir -p "$AGENT_CANON_STATE_ROOT/codex-home"
  export AGENT_CANON_STATE_ROOT AGENT_CANON_STATE_VOLUME_NAME
}}
_agent_canon_use_active_image() {{ :; }}
_agent_canon_ensure_container() {{ printf resident; }}
_agent_canon_run_controller() {{ return 0; }}
_agent_canon_volume_copy() {{
  if [[ "$1:$2" == export:codex-home ]]; then return 0; fi
  if [[ "$1:$2" == import:codex-home ]]; then
    _agent_canon_json_error volume_copy_failed "codex-home import failed"
    return $?
  fi
  return 0
}}
_agent_canon_private_feedback_sync() {{ : > {str(feedback_called)!r}; return 0; }}
bootstrap_host_entrypoint {str(repository)!r} \\
  --control-parent-root {str(control)!r} \\
  codex launch --project-root {str(project)!r}
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""

    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )

    assert completed.returncode == 2
    assert "rc=2" in completed.stdout
    assert json.loads(completed.stderr.splitlines()[-1])["code"] == "volume_copy_failed"
    assert not feedback_called.exists()


def test_container_exec_forwards_only_explicit_stdin(tmp_path: Path) -> None:
    """The one TOML call keeps stdin open without changing default execs."""
    docker = tmp_path / "docker"
    input_capture = tmp_path / "stdin.capture"
    mode_log = tmp_path / "exec.modes"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        'case "$1:$2" in\n'
        "  image:inspect) printf '%s\\n' sha256:image ;;\n"
        "  container:inspect) printf '%s\\n' container-id ;;\n"
        "  exec:*)\n"
        "    shift\n"
        '    if [[ "${1:-}" == -i ]]; then\n'
        f"      printf '%s\\n' interactive >> {str(mode_log)!r}\n"
        "      shift\n"
        f"      cat > {str(input_capture)!r}\n"
        "    else\n"
        f"      printf '%s\\n' default >> {str(mode_log)!r}\n"
        "    fi\n"
        "    printf 'native-output\\n'\n"
        "    ;;\n"
        "  *) printf 'unexpected docker argv\\n' >&2; exit 1 ;;\n"
        "esac\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    control = tmp_path / "control"
    control.mkdir()
    repository = tmp_path / "repository"
    create_source_checkout(repository)
    runtime = tmp_path / "runtime"
    runtime.mkdir()
    script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
AGENT_CANON_IMAGE_REF=agent-canon-tools:test
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_STATE_ROOT AGENT_CANON_DOCKER_CMD AGENT_CANON_IMAGE_REF
printf 'personal-config-input\\n' | _agent_canon_container_exec resident --stdin /bin/cat
_agent_canon_container_exec resident /bin/true
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 0, completed.stderr
    assert completed.stdout == "native-output\nnative-output\n"
    assert mode_log.read_text(encoding="utf-8").splitlines() == [
        "interactive",
        "default",
    ]
    assert input_capture.read_text(encoding="utf-8") == "personal-config-input\n"


def test_resident_replacement_lock_serializes_only_the_replacement(
    tmp_path: Path,
) -> None:
    """Concurrent replacement callbacks cannot overlap on one runtime."""
    runtime = tmp_path / "runtime"
    (runtime / "host-state").mkdir(parents=True)
    events = tmp_path / "events"
    script = f"""
set -eu
source {str(ADAPTER)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
_agent_canon_replace_resident_locked() {{
  printf '%s start\\n' "$AGENT_CANON_TEST_LABEL" >> {str(events)!r}
  sleep 0.15
  printf '%s end\\n' "$AGENT_CANON_TEST_LABEL" >> {str(events)!r}
}}
_agent_canon_replace_resident candidate
"""
    environment = {**os.environ, "PATH": os.environ.get("PATH", "/usr/bin:/bin")}
    first = subprocess.Popen(
        ["bash", "-c", script],
        env={**environment, "AGENT_CANON_TEST_LABEL": "first"},
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    second = subprocess.Popen(
        ["bash", "-c", script],
        env={**environment, "AGENT_CANON_TEST_LABEL": "second"},
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    first_output, first_error = first.communicate(timeout=5)
    second_output, second_error = second.communicate(timeout=5)
    assert first.returncode == 0, first_error or first_output
    assert second.returncode == 0, second_error or second_output
    assert events.read_text(encoding="utf-8").splitlines() in (
        ["first start", "first end", "second start", "second end"],
        ["second start", "second end", "first start", "first end"],
    )


def _generation_lock_fixture(
    tmp_path: Path,
) -> tuple[Path, Path, Path, Path, Path, dict[str, str]]:
    """Prepare one fake resident and observable flock/Docker boundaries."""
    image_ref = "agent-canon-tools:live"
    image_id = "sha256:" + "1" * 64
    _, _, repository, control, runtime, _state_path, _container, environment = (
        _gc_fixture(tmp_path, active=(image_ref, image_id))
    )
    tracker = tmp_path / "generation-lock-tracker"
    tracker.mkdir()
    fake_bin = tmp_path / "generation-lock-bin"
    fake_bin.mkdir()
    real_flock = shutil.which("flock")
    assert real_flock is not None
    flock_wrapper = fake_bin / "flock"
    flock_wrapper.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        "kind=${1:-}\n"
        "role=${AGENT_CANON_TEST_LOCK_ROLE:-}\n"
        'if [[ "$kind" != -s && "$kind" != -x ]]; then\n'
        '  exec "$AGENT_CANON_TEST_REAL_FLOCK" "$@"\n'
        "fi\n"
        'if [[ -n "$role" ]]; then\n'
        '  : > "$AGENT_CANON_TEST_TRACKER/$role.$kind.attempt"\n'
        "fi\n"
        'if "$AGENT_CANON_TEST_REAL_FLOCK" "$@"; then\n'
        '  if [[ -n "$role" ]]; then\n'
        '    : > "$AGENT_CANON_TEST_TRACKER/$role.$kind.acquired"\n'
        "  fi\n"
        "else\n"
        "  rc=$?\n"
        '  exit "$rc"\n'
        "fi\n",
        encoding="utf-8",
    )
    flock_wrapper.chmod(0o755)
    docker_wrapper = fake_bin / "docker"
    docker_wrapper.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"fake_docker={str(ROOT / 'tests' / 'bootstrap' / 'fake_docker.py')!r}\n"
        'if [[ "${1:-}" == exec ]]; then\n'
        "  route=${AGENT_CANON_TEST_ROUTE:?}\n"
        '  : > "$AGENT_CANON_TEST_TRACKER/$route.docker-exec-entered"\n'
        '  while [[ ! -e "$AGENT_CANON_TEST_TRACKER/$route.release-exec" ]]; do\n'
        "    sleep 0.01\n"
        "  done\n"
        '  exit "${AGENT_CANON_TEST_EXEC_STATUS:-0}"\n'
        "fi\n"
        'exec "$fake_docker" "$@"\n',
        encoding="utf-8",
    )
    docker_wrapper.chmod(0o755)
    environment = {
        **environment,
        "AGENT_CANON_DOCKER": str(docker_wrapper),
        "AGENT_CANON_LOCK_READ_ONLY": "0",
        "AGENT_CANON_TEST_TRACKER": str(tracker),
        "AGENT_CANON_TEST_EXPECTED_IMAGE_REF": image_ref,
        "AGENT_CANON_TEST_EXPECTED_IMAGE_ID": image_id,
        "AGENT_CANON_TEST_REAL_FLOCK": real_flock,
        "PATH": f"{fake_bin}:{environment.get('PATH', '/usr/bin:/bin')}",
    }
    prepare_script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_REPOSITORY_ROOT={str(repository)!r}
AGENT_CANON_CONTROL_ROOT={str(control)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(tmp_path / "agent-canon-log")!r}
AGENT_CANON_SOURCE_FREE_BUNDLE=0
export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_CONTROL_ROOT \\
  AGENT_CANON_RUNTIME_ROOT AGENT_CANON_PRIVATE_LOG_ROOT \\
  AGENT_CANON_SOURCE_FREE_BUNDLE
_agent_canon_prepare_host_runtime
"""
    prepared = subprocess.run(
        ["bash", "-c", prepare_script],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert prepared.returncode == 0, prepared.stderr
    target = tmp_path / "registered-target"
    target.mkdir()
    target_source = target.resolve()
    target_digest = hashlib.sha256(str(target_source).encode("utf-8")).hexdigest()
    (runtime / "container-state" / "mounts.tsv").write_text(
        f"target\t{target_digest}\t{target_source}\t/targets/{target_digest}\tread-only\n",
        encoding="utf-8",
    )
    return repository, control, runtime, tracker, target, environment


def _start_generation_route(
    repository: Path,
    control: Path,
    environment: dict[str, str],
    role: str,
    route: tuple[str, ...],
    *,
    status: int = 0,
) -> subprocess.Popen[str]:
    script = f"""
source {str(ADAPTER)!r}
_agent_canon_use_active_image() {{
  : > "$AGENT_CANON_TEST_TRACKER/$AGENT_CANON_TEST_ROUTE.selection"
  _agent_canon_read_active_image
}}
_agent_canon_validate_existing_container() {{
  : > "$AGENT_CANON_TEST_TRACKER/$AGENT_CANON_TEST_ROUTE.validation"
}}
_agent_canon_ensure_container() {{
  : > "$AGENT_CANON_TEST_TRACKER/$AGENT_CANON_TEST_ROUTE.ensure-${{1:-default}}"
  _agent_canon_validate_existing_container "$(_agent_canon_container_name)"
  _agent_canon_container_name
}}
_agent_canon_import_host_inputs() {{
  : > "$AGENT_CANON_TEST_TRACKER/$AGENT_CANON_TEST_ROUTE.host-input-import"
}}
_agent_canon_private_feedback_sync() {{
  [[ "$1" == "$(_agent_canon_container_name)" ]] || return 90
  [[ "$AGENT_CANON_IMAGE_REF" == "$AGENT_CANON_TEST_EXPECTED_IMAGE_REF" &&
     "$AGENT_CANON_EXPECTED_IMAGE_ID" == "$AGENT_CANON_TEST_EXPECTED_IMAGE_ID" ]] ||
    return 91
  : > "$AGENT_CANON_TEST_TRACKER/$AGENT_CANON_TEST_ROUTE.feedback"
}}
bootstrap_host_entrypoint {str(repository)!r} \\
  --control-parent-root {str(control)!r} {shlex.join(route)}
"""
    return subprocess.Popen(
        ["bash", "-c", script],
        env={
            **environment,
            "AGENT_CANON_TEST_ROUTE": role,
            "AGENT_CANON_TEST_LOCK_ROLE": role,
            "AGENT_CANON_TEST_EXEC_STATUS": str(status),
        },
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )


def _start_replacement_lock_holder(
    runtime: Path,
    tracker: Path,
    environment: dict[str, str],
    role: str,
) -> subprocess.Popen[str]:
    script = f"""
source {str(ADAPTER)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
export AGENT_CANON_RUNTIME_ROOT
_agent_canon_test_replacement() {{
  : > "$AGENT_CANON_TEST_TRACKER/{role}.replacement-entered"
  while [[ ! -e "$AGENT_CANON_TEST_TRACKER/{role}.release-replacement" ]]; do
    sleep 0.01
  done
}}
_agent_canon_with_replacement_lock _agent_canon_test_replacement
"""
    return subprocess.Popen(
        ["bash", "-c", script],
        env={
            **environment,
            "AGENT_CANON_TEST_LOCK_ROLE": role,
        },
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )


def _wait_for_generation_marker(
    marker: Path,
    processes: tuple[subprocess.Popen[str], ...],
    *,
    timeout: float = 30.0,
) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if marker.exists():
            return
        for process in processes:
            if process.poll() is not None:
                stdout, stderr = process.communicate()
                raise AssertionError(
                    f"process exited before {marker.name}: {stdout}\n{stderr}"
                )
        time.sleep(0.01)
    raise AssertionError(f"timed out waiting for {marker}")


def test_ordinary_exec_readers_share_lock_and_block_replacement(
    tmp_path: Path,
) -> None:
    """Exec and tool readers overlap while replacement waits for both."""
    repository, control, runtime, tracker, target, environment = (
        _generation_lock_fixture(tmp_path)
    )
    readers: list[subprocess.Popen[str]] = []
    writer: subprocess.Popen[str] | None = None
    try:
        first = _start_generation_route(
            repository,
            control,
            environment,
            "reader-one",
            ("exec", "--root", str(target), "--", "/bin/true"),
        )
        readers.append(first)
        _wait_for_generation_marker(
            tracker / "reader-one.docker-exec-entered", (first,)
        )
        assert (tracker / "reader-one.selection").exists()
        assert (tracker / "reader-one.validation").exists()
        assert (tracker / "reader-one.ensure-0").exists()
        assert not (tracker / "reader-one.host-input-import").exists()

        second = _start_generation_route(
            repository,
            control,
            environment,
            "reader-two",
            ("tool", "run", "--root", str(target), "rust-version", "--"),
        )
        readers.append(second)
        _wait_for_generation_marker(
            tracker / "reader-two.docker-exec-entered", (first, second)
        )
        assert (tracker / "reader-two.selection").exists()
        assert (tracker / "reader-two.validation").exists()
        assert (tracker / "reader-two.ensure-0").exists()
        assert not (tracker / "reader-two.host-input-import").exists()

        lock_path = runtime / "host-state" / "replacement.lock"
        exclusive_probe = subprocess.run(
            [
                environment["AGENT_CANON_TEST_REAL_FLOCK"],
                "-n",
                "-x",
                str(lock_path),
                "true",
            ],
            check=False,
            capture_output=True,
            text=True,
        )
        assert exclusive_probe.returncode != 0

        (tracker / "writer.release-replacement").unlink(missing_ok=True)
        writer = _start_replacement_lock_holder(runtime, tracker, environment, "writer")
        _wait_for_generation_marker(
            tracker / "writer.-x.attempt", (first, second, writer)
        )
        assert writer.poll() is None
        assert not (tracker / "writer.-x.acquired").exists()
        assert not (tracker / "writer.replacement-entered").exists()

        (tracker / "reader-one.release-exec").touch()
        (tracker / "reader-two.release-exec").touch()
        _wait_for_generation_marker(tracker / "writer.replacement-entered", (writer,))
        (tracker / "writer.release-replacement").touch()
        writer_output, writer_error = writer.communicate(timeout=30)
        assert writer.returncode == 0, writer_error or writer_output

        first_output, first_error = first.communicate(timeout=120)
        second_output, second_error = second.communicate(timeout=120)
        assert first.returncode == 0, first_error or first_output
        assert second.returncode == 0, second_error or second_output
        assert (tracker / "reader-one.feedback").exists()
        assert (tracker / "reader-two.feedback").exists()
        assert not (tracker / "reader-one.host-input-import").exists()
        assert not (tracker / "reader-two.host-input-import").exists()
    finally:
        for role in ("reader-one", "reader-two", "writer"):
            (tracker / f"{role}.release-exec").touch()
            (tracker / f"{role}.release-replacement").touch()
        all_processes = list(readers)
        if writer is not None:
            all_processes.append(writer)
        for process in all_processes:
            if process.poll() is None:
                process.terminate()
            try:
                process.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.communicate(timeout=10)


def test_ordinary_exec_waits_for_writer_and_failure_releases_lock(
    tmp_path: Path,
) -> None:
    """An exclusive replacement blocks selection and resumes after failed exec."""
    repository, control, runtime, tracker, target, environment = (
        _generation_lock_fixture(tmp_path)
    )
    processes: list[subprocess.Popen[str]] = []
    try:
        first_writer = _start_replacement_lock_holder(
            runtime, tracker, environment, "writer-one"
        )
        processes.append(first_writer)
        _wait_for_generation_marker(
            tracker / "writer-one.replacement-entered", (first_writer,)
        )

        reader = _start_generation_route(
            repository,
            control,
            environment,
            "reader-fails",
            ("exec", "--root", str(target), "--", "/bin/true"),
            status=42,
        )
        processes.append(reader)
        _wait_for_generation_marker(
            tracker / "reader-fails.-s.attempt", (first_writer, reader)
        )
        assert not (tracker / "reader-fails.-s.acquired").exists()
        assert not (tracker / "reader-fails.selection").exists()
        assert not (tracker / "reader-fails.validation").exists()
        assert not (tracker / "reader-fails.docker-exec-entered").exists()
        assert reader.poll() is None

        (tracker / "writer-one.release-replacement").touch()
        writer_output, writer_error = first_writer.communicate(timeout=30)
        assert first_writer.returncode == 0, writer_error or writer_output
        _wait_for_generation_marker(
            tracker / "reader-fails.docker-exec-entered", (reader,)
        )
        assert (tracker / "reader-fails.selection").exists()
        assert (tracker / "reader-fails.validation").exists()
        assert (tracker / "reader-fails.ensure-0").exists()

        (tracker / "writer-two.release-replacement").touch()
        second_writer = _start_replacement_lock_holder(
            runtime, tracker, environment, "writer-two"
        )
        processes.append(second_writer)
        _wait_for_generation_marker(
            tracker / "writer-two.-x.attempt", (reader, second_writer)
        )
        assert not (tracker / "writer-two.-x.acquired").exists()
        assert not (tracker / "writer-two.replacement-entered").exists()

        (tracker / "reader-fails.release-exec").touch()
        reader_output, reader_error = reader.communicate(timeout=120)
        assert reader.returncode == 42, reader_error or reader_output
        assert not (tracker / "reader-fails.feedback").exists()
        assert not (tracker / "reader-fails.host-input-import").exists()

        _wait_for_generation_marker(
            tracker / "writer-two.replacement-entered", (second_writer,)
        )
        writer_output, writer_error = second_writer.communicate(timeout=30)
        assert second_writer.returncode == 0, writer_error or writer_output
    finally:
        for role in ("reader-fails", "writer-one", "writer-two"):
            (tracker / f"{role}.release-exec").touch()
            (tracker / f"{role}.release-replacement").touch()
        for process in processes:
            if process.poll() is None:
                process.terminate()
            try:
                process.communicate(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.communicate(timeout=10)


def test_replacement_candidate_inspect_failure_stops_before_transaction_callbacks(
    tmp_path: Path,
) -> None:
    """A missing candidate is reported before ensure or state publication."""
    runtime = tmp_path / "runtime"
    (runtime / "host-state").mkdir(parents=True)
    marker = tmp_path / "callbacks"
    docker_calls = tmp_path / "docker.calls"
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        f"printf '%s\\n' docker >> {str(docker_calls)!r}\n"
        "exit 1\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
_agent_canon_ensure_container() {{ printf '%s\\n' ensure >> {str(marker)!r}; return 9; }}
_agent_canon_record_active_container() {{ printf '%s\\n' active >> {str(marker)!r}; return 0; }}
_agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 2
    assert '"code":"candidate_image_missing"' in completed.stderr
    assert not marker.exists()
    assert "up_to_date" not in completed.stdout


def test_replacement_ensure_failure_does_not_publish_active_state(
    tmp_path: Path,
) -> None:
    """A failed candidate ensure returns a typed error before active write."""
    runtime = tmp_path / "runtime"
    (runtime / "host-state").mkdir(parents=True)
    marker = tmp_path / "callbacks"
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "if [[ \"$1:$2\" == image:inspect ]]; then printf 'sha256:candidate\\n'; exit 0; fi\n"
        'if [[ "$1:$2" == container:inspect ]]; then exit 1; fi\n'
        'if [[ "$1:$2" == image:rm ]]; then exit 0; fi\n'
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_CONTROL_ROOT={str(tmp_path)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
_agent_canon_ensure_container() {{ printf '%s\\n' ensure >> {str(marker)!r}; return 9; }}
_agent_canon_record_active_container() {{ printf '%s\\n' active >> {str(marker)!r}; return 0; }}
_agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 2
    assert '"code":"candidate_unhealthy"' in completed.stderr
    assert marker.read_text(encoding="utf-8").splitlines() == ["ensure"]
    assert not (runtime / "host-state" / "active-image.tsv").exists()
    assert "up_to_date" not in completed.stdout


def test_replacement_rollback_failure_is_reported_after_controller_failure(
    tmp_path: Path,
) -> None:
    """A failed recovery path remains a typed rollback failure."""
    runtime = tmp_path / "runtime"
    (runtime / "host-state").mkdir(parents=True)
    (runtime / "container-state").mkdir()
    docker = tmp_path / "docker"
    control_digest = hashlib.sha256(str(tmp_path).encode("utf-8")).hexdigest()
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "if [[ \"$1:$2\" == image:inspect ]]; then printf 'sha256:candidate\\n'; fi\n"
        "if [[ \"$1:$2\" == container:inspect && \"$4\" == '{{.Id}}' ]]; then printf 'container-old\\n'; fi\n"
        'if [[ "$1:$2" == container:inspect && "$4" == *io.agent-canon.runtime* ]]; then printf \'shared-v1\\n\'; fi\n'
        f'if [[ "$1:$2" == container:inspect && "$4" == *io.agent-canon.control-root-digest* ]]; then printf \'{control_digest}\\n\'; fi\n'
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_CONTROL_ROOT={str(tmp_path)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
mkdir -p "$AGENT_CANON_STATE_ROOT"
: > "$AGENT_CANON_STATE_ROOT/mounts.tsv"
_agent_canon_use_active_image() {{
  AGENT_CANON_IMAGE_REF=old-ref
  AGENT_CANON_ACTIVE_IMAGE_ID=sha256:old
  AGENT_CANON_EXPECTED_IMAGE_ID=sha256:old
  export AGENT_CANON_IMAGE_REF AGENT_CANON_ACTIVE_IMAGE_ID AGENT_CANON_EXPECTED_IMAGE_ID
}}
_agent_canon_validate_existing_container() {{ :; }}
_agent_canon_write_rollback_plan() {{ :; }}
_agent_canon_ensure_container() {{ printf 'candidate\\n'; }}
_agent_canon_run_controller() {{ return 9; }}
_agent_canon_restore_candidate_failure() {{ return 7; }}
_agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 2
    assert '"code":"rollback_failed"' in completed.stderr
    assert "up_to_date" not in completed.stdout


@pytest.mark.parametrize(
    ("control_label", "mounts", "expected_rc", "expected_code", "expect_teardown"),
    [
        ("owned", "", 0, None, True),
        ("owned", "", 0, "global_links_deferred", True),
        ("foreign", "", 2, "container_ownership_mismatch", False),
        (
            "owned",
            "target\tmissing-digest\t/tmp/does-not-exist\t/targets/missing-digest\tread-only\n",
            0,
            None,
            True,
        ),
        (
            "owned",
            "target\tbroad-digest\t__CONTROL_ROOT__\t/targets/broad-digest\tread-only\n",
            2,
            "mount_manifest_invalid",
            False,
        ),
    ],
)
def test_owned_resident_replacement_classifies_before_drift_and_teardown(
    tmp_path: Path,
    control_label: str,
    mounts: str,
    expected_rc: int,
    expected_code: str | None,
    expect_teardown: bool,
) -> None:
    """Repair owned drift, but preserve foreign or invalid-target residents."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    (runtime / "host-state").mkdir(parents=True)
    state_root.mkdir()
    mounts = mounts.replace("__CONTROL_ROOT__", str(tmp_path))
    (state_root / "mounts.tsv").write_text(mounts, encoding="utf-8")
    marker = tmp_path / "docker.calls"
    control_digest = hashlib.sha256(str(tmp_path).encode("utf-8")).hexdigest()
    owner_label = control_digest if control_label == "owned" else "foreign-control-root"
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(marker)!r}\n"
        "if [[ \"$1:$2\" == image:inspect ]]; then printf 'sha256:candidate\\n'; exit 0; fi\n"
        'if [[ "$1:$2" == container:inspect ]]; then\n'
        "  if [[ \"${4:-}\" == '{{.Id}}' ]]; then printf 'container-old\\n'; fi\n"
        "  if [[ \"${4:-}\" == *io.agent-canon.runtime* ]]; then printf 'shared-v1\\n'; fi\n"
        f"  if [[ \"${{4:-}}\" == *io.agent-canon.control-root-digest* ]]; then printf '{owner_label}\\n'; fi\n"
        "  exit 0\n"
        "fi\n"
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_CONTROL_ROOT={str(tmp_path)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
_agent_canon_use_active_image() {{
  AGENT_CANON_IMAGE_REF=candidate
  AGENT_CANON_ACTIVE_IMAGE_ID=sha256:candidate
  AGENT_CANON_EXPECTED_IMAGE_ID=sha256:candidate
  export AGENT_CANON_IMAGE_REF AGENT_CANON_ACTIVE_IMAGE_ID AGENT_CANON_EXPECTED_IMAGE_ID
}}
_agent_canon_validate_existing_container() {{ return 9; }}
_agent_canon_write_rollback_plan() {{ :; }}
_agent_canon_ensure_container() {{ printf 'candidate\\n'; }}
    _agent_canon_run_controller() {{ :; }}
    _agent_canon_record_active_container() {{ :; }}
    _agent_canon_install_global_links() {{ return {23 if expected_code == "global_links_deferred" else 0}; }}
    _agent_canon_publish_controller_projection() {{ :; }}
    _agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == expected_rc
    if expected_code is not None:
        assert f'"code":"{expected_code}"' in completed.stderr
    calls = marker.read_text(encoding="utf-8").splitlines()
    teardown = any(call.startswith("stop ") for call in calls) and any(
        call.startswith("rm ") for call in calls
    )
    assert teardown is expect_teardown


def test_replacement_preserves_resident_when_identity_changes_before_teardown(
    tmp_path: Path,
) -> None:
    """Recheck the captured ID/labels under lock before any stop or rm."""
    runtime = tmp_path / "runtime"
    state_root = runtime / "container-state"
    (runtime / "host-state").mkdir(parents=True)
    state_root.mkdir()
    (state_root / "mounts.tsv").write_text("", encoding="utf-8")
    calls = tmp_path / "docker.calls"
    id_reads = tmp_path / "id-reads"
    id_reads.write_text("0\n", encoding="utf-8")
    control_digest = hashlib.sha256(str(tmp_path).encode("utf-8")).hexdigest()
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(calls)!r}\n"
        "if [[ \"$1:$2\" == image:inspect ]]; then printf 'sha256:candidate\\n'; exit 0; fi\n"
        'if [[ "$1:$2" == container:inspect ]]; then\n'
        f"  if [[ \"${{4:-}}\" == *Id* ]]; then n=$(< {str(id_reads)!r}); n=$((n + 1)); printf '%s\\n' \"$n\" > {str(id_reads)!r}; if ((n == 1)); then printf 'container-old\\n'; else printf 'container-new\\n'; fi; fi\n"
        "  if [[ \"${4:-}\" == *io.agent-canon.runtime* ]]; then printf 'shared-v1\\n'; fi\n"
        f"  if [[ \"${{4:-}}\" == *io.agent-canon.control-root-digest* ]]; then printf '{control_digest}\\n'; fi\n"
        "  exit 0\n"
        "fi\n"
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    script = f"""
source {str(ADAPTER)!r}
set +e
AGENT_CANON_CONTROL_ROOT={str(tmp_path)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(state_root)!r}
AGENT_CANON_DOCKER_CMD={str(docker)!r}
_agent_canon_use_active_image() {{
  AGENT_CANON_IMAGE_REF=old-ref
  AGENT_CANON_ACTIVE_IMAGE_ID=sha256:old
  AGENT_CANON_EXPECTED_IMAGE_ID=sha256:old
  export AGENT_CANON_IMAGE_REF AGENT_CANON_ACTIVE_IMAGE_ID AGENT_CANON_EXPECTED_IMAGE_ID
}}
_agent_canon_write_rollback_plan() {{ :; }}
_agent_canon_replace_resident candidate
rc=$?
printf 'rc=%s\\n' "$rc"
exit "$rc"
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 2
    assert '"code":"replacement_readback_failed"' in completed.stderr
    calls_text = calls.read_text(encoding="utf-8")
    assert "stop " not in calls_text
    assert "rm " not in calls_text


@pytest.mark.parametrize("operation", ["update"])
def test_update_rejects_foreign_before_candidate_build(
    tmp_path: Path, operation: str
) -> None:
    """An explicit image ref isolates the foreign-owner gate from key derivation."""
    repository = tmp_path / "agent-canon"
    control = tmp_path / "control"
    repository.mkdir()
    control.mkdir()
    calls = tmp_path / "docker.calls"
    docker = tmp_path / "docker"
    docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        f"printf '%s\\n' \"$*\" >> {str(calls)!r}\n"
        'if [[ "$1:$2" == container:inspect ]]; then\n'
        "  if [[ \"${4:-}\" == *Config.Image* ]]; then printf 'foreign-image:existing\\n'; fi\n"
        "  if [[ \"${4:-}\" == *Id* ]]; then printf 'container-foreign\\n'; fi\n"
        "  if [[ \"${4:-}\" == *io.agent-canon.runtime* ]]; then printf 'shared-v1\\n'; fi\n"
        "  if [[ \"${4:-}\" == *io.agent-canon.control-root-digest* ]]; then printf 'foreign-control-root\\n'; fi\n"
        "  exit 0\n"
        "fi\n"
        "if [[ \"$1:$2\" == image:inspect ]]; then printf '%s\\n' sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff; exit 0; fi\n"
        'if [[ "$1" == build ]]; then exit 99; fi\n'
        "exit 0\n",
        encoding="utf-8",
    )
    docker.chmod(0o755)
    completed = subprocess.run(
        [
            str(BOOTSTRAP),
            "--repository-root",
            str(repository),
            "--control-parent-root",
            str(control),
            operation,
            "--image-ref",
            "agent-canon-tools:candidate",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "AGENT_CANON_DOCKER": str(docker)},
    )
    assert completed.returncode == 2
    assert '"code":"container_ownership_mismatch"' in completed.stderr
    assert "build " not in calls.read_text(encoding="utf-8")
    assert not (repository / ".runtime").exists()


@pytest.mark.parametrize("operation", ["install", "update"])
def test_gpu006_stale_source_sync_mount_is_recreated_by_public_route(
    tmp_path: Path, operation: str
) -> None:
    """GPU006 fixture: old owned resident converges through install/update."""
    fixture = json.loads(GPU006_FIXTURE.read_text(encoding="utf-8"))
    assert fixture["fixture"] == "GPU006 stale source-sync mount"
    assert fixture["resident"]["missing_mounts"] == ["/var/lib/agent-canon/source-sync"]
    repository = tmp_path / "agent-canon"
    # Both routes use a local origin.  Install deliberately exercises a
    # detached checkout; SourceSync must leave it on local main.
    control = tmp_path
    create_source_checkout(repository)
    subprocess.run(
        ["git", "-C", str(repository), "update-ref", "refs/heads/main", "HEAD"],
        check=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "remote", "set-url", "origin", str(repository)],
        check=True,
    )
    if operation == "install":
        current_head = subprocess.run(
            ["git", "-C", str(repository), "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        subprocess.run(
            ["git", "-C", str(repository), "switch", "--detach", current_head],
            check=True,
            capture_output=True,
        )
    # Runtime state belongs to the selected control root, not the source checkout.
    runtime = control / ".runtime"
    state_path = tmp_path / "docker-state.json"
    calls_path = tmp_path / "docker-calls"
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    resident = fixture["resident"]
    old_image_ref = resident["image_ref"]
    old_image_id = resident["image_id"]
    container_name = f"agent-canon-tools-{control_digest[:16]}"
    private_log = tmp_path / "agent-canon-log"
    valid_target = tmp_path / "valid-target"
    valid_target.mkdir()
    stale_target = tmp_path / "removed-agent-canon"
    stale_digest = hashlib.sha256(str(stale_target).encode("utf-8")).hexdigest()
    valid_digest = hashlib.sha256(str(valid_target).encode("utf-8")).hexdigest()
    mount_manifest = runtime / "container-state" / "mounts.tsv"
    mount_manifest.parent.mkdir(parents=True)
    mount_manifest.write_text(
        f"target\t{stale_digest}\t{stale_target}\t/targets/{stale_digest}\tread-only\n"
        f"target\t{valid_digest}\t{valid_target}\t/targets/{valid_digest}\tread-only\n",
        encoding="utf-8",
    )
    old_mount_sources = {
        "container-state": (
            runtime / "container-state",
            "/var/lib/agent-canon/runtime",
            True,
        ),
        "private-log": (private_log, "/var/lib/agent-canon/private-log", False),
        "mount-registry": (
            runtime / "container-state" / "mounts.toml",
            "/var/lib/agent-canon/mount-registry.toml",
            False,
        ),
    }
    old_mounts = [
        {
            "Type": "bind",
            "Source": str(source),
            "Destination": destination,
            "RW": rw,
            "Mode": "rw" if rw else "ro",
        }
        for source, destination, rw in old_mount_sources.values()
    ]
    assert fixture["expected"]["source_sync_mount"] not in {
        mount["Destination"] for mount in old_mounts
    }
    old_labels = {
        key: value.replace("CONTROL_ROOT_DIGEST", control_digest)
        for key, value in resident["labels"].items()
    }
    state_path.write_text(
        json.dumps(
            {
                "images": {
                    old_image_ref: {
                        "Id": old_image_id,
                        "RepoTags": [old_image_ref],
                        "Config": {"Labels": old_labels},
                    }
                },
                "containers": {
                    container_name: {
                        "Id": resident["id"],
                        "Name": "/" + container_name,
                        "Config": {"Image": old_image_ref, "Labels": old_labels},
                        "State": {"Running": True, "Health": {"Status": "healthy"}},
                        "HostConfig": {
                            "ReadonlyRootfs": True,
                            "NetworkMode": "none",
                            "Memory": 4294967296,
                            "PidsLimit": 512,
                            "NanoCpus": 2000000000,
                            "CapDrop": ["ALL"],
                            "SecurityOpt": ["no-new-privileges"],
                            "Tmpfs": {"/tmp": ""},
                        },
                        "Mounts": old_mounts,
                        "MountSnapshots": {},
                    }
                },
                "next": 1,
                "next_image": 2,
            }
        ),
        encoding="utf-8",
    )
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    completed = subprocess.run(
        [
            "timeout",
            "60s",
            str(BOOTSTRAP),
            "--repository-root",
            str(repository),
            "--control-parent-root",
            str(control),
            operation,
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "HOME": str(tmp_path),
            "AGENT_CANON_DOCKER": str(fake_docker),
            "FAKE_DOCKER_STATE": str(state_path),
            "FAKE_DOCKER_CALLS": str(calls_path),
            "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
        },
    )
    assert completed.returncode == 0, completed.stderr
    assert "container_ownership_mismatch" not in completed.stderr
    receipts = [
        json.loads(line)
        for line in completed.stdout.splitlines()
        if line.startswith("{")
    ]
    assert receipts[-1]["status"] == "ok"
    assert receipts[-1]["operation"] == operation
    result = json.loads(state_path.read_text(encoding="utf-8"))
    assert resident["id"] not in {
        record["Id"] for record in result["containers"].values()
    }
    replacement = result["containers"][container_name]
    assert replacement["Config"]["Image"] != old_image_ref
    assert replacement["Config"]["Labels"] == {
        "io.agent-canon.runtime": "shared-v1",
        "io.agent-canon.control-root-digest": control_digest,
    }
    assert result["images"][replacement["Config"]["Image"]]["Id"] != old_image_id
    assert replacement["State"]["Health"]["Status"] == fixture["expected"]["health"]
    if operation == "install":
        source_sync = json.loads(
            (runtime / "source-sync" / "source-sync.json").read_text(encoding="utf-8")
        )
        source_head = subprocess.run(
            ["git", "-C", str(repository), "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        assert source_sync["status"] == "success"
        assert source_sync["source_head"] == source_head
    expected_mounts = {
        "/var/lib/agent-canon",
        "/var/lib/agent-canon/source-sync",
        "/opt/agent-canon/source",
    }
    if operation != "install":
        expected_mounts.add(f"/targets/{valid_digest}")
    assert {mount["Destination"] for mount in replacement["Mounts"]} == expected_mounts
    assert f"/targets/{stale_digest}" not in {
        mount["Destination"] for mount in replacement["Mounts"]
    }
    security = fixture["expected"]["security"]
    assert replacement["HostConfig"]["ReadonlyRootfs"] is security["readonly_rootfs"]
    assert replacement["HostConfig"]["NetworkMode"] == security["network"]
    assert replacement["HostConfig"]["NanoCpus"] == security["cpus"]
    assert replacement["HostConfig"]["Memory"] == security["memory"]
    assert replacement["HostConfig"]["PidsLimit"] == security["pids"]
    assert replacement["HostConfig"]["CapDrop"] == security["cap_drop"]
    assert replacement["HostConfig"]["SecurityOpt"] == security["security_opt"]
    calls = calls_path.read_text(encoding="utf-8").splitlines()
    pull_index = next(
        index for index, call in enumerate(calls) if call.startswith("pull\t")
    )
    stop_index = next(
        index for index, call in enumerate(calls) if call.startswith("stop\t")
    )
    # The image is prepared before an existing resident is stopped (#1853).
    assert pull_index < stop_index
    assert resident["id"] in calls[stop_index]
    rollback_tagged = any(
        old_image_id in call for call in calls if call.startswith("tag\t")
    )
    assert rollback_tagged == (operation != "install")
    if operation == "install":
        assert (
            subprocess.run(
                [
                    "git",
                    "-C",
                    str(repository),
                    "symbolic-ref",
                    "--quiet",
                    "--short",
                    "HEAD",
                ],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            == "main"
        )
        assert (
            subprocess.run(
                ["git", "-C", str(repository), "rev-parse", "HEAD"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
            == subprocess.run(
                ["git", "-C", str(repository), "rev-parse", "origin/main"],
                check=True,
                capture_output=True,
                text=True,
            ).stdout.strip()
        )


@pytest.mark.parametrize(
    ("install_args", "pull_fails", "health_polls", "profile_drift"),
    [
        ((), False, "0", ""),
        (("--local-build",), False, "0", ""),
        ((), True, "0", ""),
        ((), False, "1000", ""),
        ((), False, "0", "network"),
    ],
)
def test_public_clean_install_uses_tracked_skills_and_first_target(
    tmp_path: Path,
    native_cli_input: Path,
    install_args: tuple[str, ...],
    pull_fails: bool,
    health_polls: str,
    profile_drift: str,
) -> None:
    """Install from empty state, then reconstruct over stale runtime residue."""
    home = tmp_path / "home"
    home.mkdir()
    origin = tmp_path / "origin.git"
    publisher = tmp_path / "publisher"
    subprocess.run(
        ["git", "init", "--bare", "--initial-branch=main", str(origin)],
        check=True,
        capture_output=True,
    )
    create_source_checkout(publisher)
    subprocess.run(
        ["git", "-C", str(publisher), "push", str(origin), "HEAD:refs/heads/main"],
        check=True,
        capture_output=True,
    )
    repository = home / "agent-canon"
    subprocess.run(
        ["git", "clone", "--no-hardlinks", str(origin), str(repository)],
        check=True,
        capture_output=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "branch", "-M", "main"],
        check=True,
        capture_output=True,
    )
    fake_state = tmp_path / "docker-state.json"
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    docker_calls = tmp_path / "docker-calls.tsv"
    environment = {
        **os.environ,
        "HOME": str(home),
        "AGENT_CANON_NATIVE_BIN": str(native_cli_input),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(fake_state),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
        "FAKE_DOCKER_FAIL_PULL": "1" if pull_fails else "0",
        "FAKE_DOCKER_HEALTH_POLLS": health_polls,
        "FAKE_DOCKER_DRIFT_ON_HEALTH": profile_drift,
        "FAKE_DOCKER_CALLS": str(docker_calls),
    }
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(home),
    ]
    personal_skills = repository / ".codex" / "personal" / "skills"
    assert not (repository / ".runtime").exists()
    assert list(personal_skills.glob("*/SKILL.md"))

    installed = subprocess.run(
        [*common, "install", *install_args],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert installed.returncode == 0, installed.stderr
    if health_polls == "1000":
        assert '"code":"container_health_pending"' in installed.stderr
    operations = [
        line.split("\t", 1)[0] for line in docker_calls.read_text().splitlines()
    ]
    assert ("build" in operations) == bool(install_args or pull_fails)
    assert ("pull" in operations) == (not install_args)
    if pull_fails:
        prior = json.loads(fake_state.read_text())
        failed = subprocess.run(
            [*common, "install", "--image-ref", "ghcr.io/example/unavailable:fixture"],
            check=False,
            capture_output=True,
            text=True,
            env={**environment, "FAKE_DOCKER_FAIL_BUILD": "1"},
        )
        assert failed.returncode == 2
        assert '"code":"candidate_image_build_failed"' in failed.stderr
        assert json.loads(fake_state.read_text())["containers"] == prior["containers"]
    assert (home / ".runtime").is_dir()
    assert personal_skills.is_dir()
    assert list(personal_skills.glob("*/SKILL.md"))
    assert (
        subprocess.run(
            ["git", "-C", str(repository), "branch", "--show-current"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        == "main"
    )
    assert (
        subprocess.run(
            ["git", "-C", str(repository), "rev-parse", "HEAD"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        == subprocess.run(
            ["git", "-C", str(repository), "rev-parse", "origin/main"],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
    )

    started = subprocess.run(
        [*common, "start"], check=False, capture_output=True, text=True, env=environment
    )
    assert started.returncode == 0, started.stderr
    if profile_drift:
        assert '"code":"container_profile_drift"' in started.stderr
    added = subprocess.run(
        [
            *common,
            "target",
            "add",
            "--root",
            str(repository),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert added.returncode == 0, added.stderr
    mounts = (
        (home / ".runtime" / "container-state" / "mounts.tsv")
        .read_text(encoding="utf-8")
        .splitlines()
    )
    assert len(mounts) == 1
    assert mounts[0].split("\t")[2] == str(repository.resolve())

    wrapper = subprocess.run(
        [str(repository / "tools" / "bin" / "agent-canon"), "--version"],
        check=False,
        capture_output=True,
        text=True,
        env={
            **environment,
            "AGENT_CANON_CONTROL_PARENT_ROOT": str(home),
        },
    )
    assert wrapper.returncode == 0, wrapper.stderr
    assert wrapper.stdout.strip() == "agent-canon 0.1.0"

    # Keep an unrelated image in the daemon while the second install replaces
    # the resident.  Cleanup must remove only the generated rollback tag and
    # must leave the active image (even when both tags resolve to one ID) and
    # unrelated images untouched.
    foreign_ref = "foreign-tools:keep"
    foreign_id = "sha256:" + "f" * 64
    docker_state = json.loads(fake_state.read_text(encoding="utf-8"))
    docker_state["images"][foreign_ref] = {
        "Id": foreign_id,
        "RepoTags": [foreign_ref],
        "Config": {"Labels": {}},
        "SourceRoot": str(ROOT),
    }
    fake_state.write_text(json.dumps(docker_state), encoding="utf-8")

    state_root = home / ".runtime" / "container-state"
    docker_state = json.loads(fake_state.read_text(encoding="utf-8"))
    control_digest = hashlib.sha256(str(home.resolve()).encode("utf-8")).hexdigest()
    volume_root = Path(
        docker_state["volumes"][f"agent-canon-runtime-{control_digest}"]["Mountpoint"]
    )
    stale_target = home / "removed-agent-canon"
    stale_digest = hashlib.sha256(str(stale_target).encode("utf-8")).hexdigest()
    stale_state = json.loads(
        (volume_root / "runtime" / "state.json").read_text(encoding="utf-8")
    )
    stale_state["targets"] = {
        stale_digest: {
            "root": str(stale_target),
            "host_root": str(stale_target),
            "mode": "read-only",
            "digest": stale_digest,
        }
    }
    stale_state["rollback_generation"] = "generation-stale"
    (volume_root / "runtime" / "state.json").write_text(
        json.dumps(stale_state), encoding="utf-8"
    )
    (state_root / "mounts.tsv").write_text(
        f"target\t{stale_digest}\t{stale_target}\t/targets/{stale_digest}\tread-only\n",
        encoding="utf-8",
    )
    (state_root / "rollback-plan.tsv").write_text(
        "schema\tagent-canon.rollback-plan.v1\n", encoding="utf-8"
    )
    (volume_root / "runtime" / "generations" / "stale-generation").mkdir()
    preserved_surfaces = {}
    for name in ("spool", "archive", "cache", "codex-home"):
        preserved = state_root / name / "preexisting-host-data.txt"
        preserved.write_text(f"{name}\n", encoding="utf-8")
        preserved_surfaces[name] = preserved

    repeated_install = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert repeated_install.returncode == 0, repeated_install.stderr
    assert not (state_root / "rollback-plan.tsv").exists()
    assert not (volume_root / "runtime" / "generations" / "stale-generation").exists()
    assert (state_root / "mounts.tsv").read_text(encoding="utf-8") == ""
    for name, preserved in preserved_surfaces.items():
        assert preserved.read_text(encoding="utf-8") == f"{name}\n"
    docker_state = json.loads(fake_state.read_text(encoding="utf-8"))
    active_values = dict(
        line.split("\t", 1)
        for line in (home / ".runtime" / "host-state" / "active-image.tsv")
        .read_text(encoding="utf-8")
        .splitlines()
    )
    assert (
        docker_state["images"][active_values["image-ref"]]["Id"]
        == active_values["image-id"]
    )
    assert docker_state["images"][foreign_ref]["Id"] == foreign_id
    assert not any("-rollback-" in key for key in docker_state["images"])

    repeated_add = subprocess.run(
        [
            *common,
            "target",
            "add",
            "--root",
            str(repository),
            "--mode",
            "read-only",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert repeated_add.returncode == 0, repeated_add.stderr
    assert json.loads(repeated_add.stdout)["code"] == "target_registered"
    assert (
        len(
            (home / ".runtime" / "container-state" / "mounts.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
        )
        == 1
    )


def test_failed_install_removes_candidate_and_can_rebuild_with_preserved_data(
    tmp_path: Path,
) -> None:
    """Install preserves the volume and retries through a fresh activation."""
    home = tmp_path / "home"
    home.mkdir()
    origin = tmp_path / "origin.git"
    publisher = tmp_path / "publisher"
    subprocess.run(
        ["git", "init", "--bare", "--initial-branch=main", str(origin)],
        check=True,
        capture_output=True,
    )
    create_source_checkout(publisher)
    subprocess.run(
        ["git", "-C", str(publisher), "push", str(origin), "HEAD:refs/heads/main"],
        check=True,
        capture_output=True,
    )
    repository = home / "agent-canon"
    subprocess.run(
        ["git", "clone", "--no-hardlinks", str(origin), str(repository)],
        check=True,
        capture_output=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "branch", "-M", "main"],
        check=True,
        capture_output=True,
    )

    fake_state = tmp_path / "docker-state.json"
    calls = tmp_path / "docker.calls"
    fake_docker = ROOT / "tests" / "bootstrap" / "fake_docker.py"
    environment = {
        **os.environ,
        "HOME": str(home),
        "AGENT_CANON_DOCKER": str(fake_docker),
        "FAKE_DOCKER_STATE": str(fake_state),
        "FAKE_DOCKER_CALLS": str(calls),
        "FAKE_DOCKER_VALID_IMAGE_IDS": "1",
    }
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(home),
    ]

    installed = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert installed.returncode == 0, installed.stderr

    runtime = home / ".runtime"
    state_root = runtime / "container-state"
    active_image = runtime / "host-state" / "active-image.tsv"
    active_values = dict(
        line.split("\t", 1)
        for line in active_image.read_text(encoding="utf-8").splitlines()
    )
    container_name = (
        "agent-canon-tools-"
        + hashlib.sha256(str(home.resolve()).encode("utf-8")).hexdigest()[:16]
    )
    before = json.loads(fake_state.read_text(encoding="utf-8"))
    old_resident = before["containers"][container_name]
    old_image_ref = active_values["image-ref"]
    old_image_id = active_values["image-id"]
    assert old_resident["Config"]["Image"] == old_image_ref

    foreign_ref = "foreign-tools:keep"
    foreign_record = {
        "Id": "sha256:" + "f" * 64,
        "RepoTags": [foreign_ref],
        "Config": {"Labels": {}},
        "SourceRoot": str(ROOT),
    }
    before["images"][foreign_ref] = foreign_record
    fake_state.write_text(json.dumps(before), encoding="utf-8")
    volume_name = (
        "agent-canon-runtime-"
        + hashlib.sha256(str(home.resolve()).encode("utf-8")).hexdigest()
    )
    volume_root = Path(before["volumes"][volume_name]["Mountpoint"])
    saved_archive = volume_root / "archive" / "previous-report.txt"
    saved_archive.write_text("preserved\n", encoding="utf-8")

    failed = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env={
            **environment,
            "FAKE_DOCKER_FAIL_CONTROLLER_OPERATION": "install",
            "FAKE_DOCKER_FAIL_CONTROLLER_RC": "41",
        },
    )
    assert failed.returncode == 41, failed.stderr

    after = json.loads(fake_state.read_text(encoding="utf-8"))
    assert container_name not in after["containers"]
    assert not active_image.exists()
    assert after["volumes"][volume_name]["Mountpoint"] == str(volume_root)
    assert saved_archive.read_text(encoding="utf-8") == "preserved\n"
    assert not (state_root / "rollback-plan.tsv").exists()
    assert not (state_root / ".pending-rollback-plan.tsv").exists()

    rollback_refs = [
        fields[2]
        for fields in (
            line.split("\t") for line in calls.read_text(encoding="utf-8").splitlines()
        )
        if len(fields) == 3 and fields[0] == "tag" and "-rollback-" in fields[2]
    ]
    assert not rollback_refs
    assert after["images"][old_image_ref]["Id"] == old_image_id
    assert after["images"][foreign_ref] == foreign_record

    retried = subprocess.run(
        [*common, "install"],
        check=False,
        capture_output=True,
        text=True,
        env=environment,
    )
    assert retried.returncode == 0, retried.stderr
    rebuilt = json.loads(fake_state.read_text(encoding="utf-8"))
    assert rebuilt["containers"][container_name]["State"]["Running"] is True
    assert saved_archive.read_text(encoding="utf-8") == "preserved\n"
    assert active_image.is_file()


def test_real_docker_public_clean_install_e2e(tmp_path: Path) -> None:
    """Run the exact clean public install path against a real Docker daemon."""
    if os.environ.get("AGENT_CANON_RUN_REAL_CLEAN_E2E") != "1":
        pytest.skip("set AGENT_CANON_RUN_REAL_CLEAN_E2E=1 to run the Docker acceptance")
    docker = shutil.which("docker")
    if docker is None:
        pytest.skip("Docker is unavailable")
    daemon = subprocess.run(
        [docker, "info"], check=False, capture_output=True, text=True, timeout=15
    )
    if daemon.returncode != 0:
        pytest.skip("Docker daemon is unavailable")
    docker_host = subprocess.check_output(
        [docker, "context", "inspect", "--format", "{{.Endpoints.docker.Host}}"],
        text=True,
    ).strip()

    home = tmp_path / "home"
    home.mkdir()
    origin = tmp_path / "origin.git"
    publisher = tmp_path / "publisher"
    subprocess.run(
        ["git", "init", "--bare", "--initial-branch=main", str(origin)],
        check=True,
        capture_output=True,
    )
    create_source_checkout(publisher)
    subprocess.run(
        ["git", "-C", str(publisher), "push", str(origin), "HEAD:refs/heads/main"],
        check=True,
        capture_output=True,
    )
    repository = home / "agent-canon"
    subprocess.run(
        ["git", "clone", "--no-hardlinks", str(origin), str(repository)],
        check=True,
        capture_output=True,
    )
    subprocess.run(
        ["git", "-C", str(repository), "branch", "-M", "main"],
        check=True,
        capture_output=True,
    )
    personal_skills = repository / ".codex" / "personal" / "skills"
    runtime = repository / ".runtime"
    container_name = (
        "agent-canon-tools-"
        + hashlib.sha256(str(home.resolve()).encode("utf-8")).hexdigest()[:16]
    )
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(repository),
        "--control-parent-root",
        str(home),
    ]
    environment = {
        **os.environ,
        "HOME": str(home),
        "XDG_CONFIG_HOME": str(home / ".config"),
        "AGENT_CANON_DOCKER": docker,
        "DOCKER_HOST": docker_host,
    }
    assert not runtime.exists()
    assert list(personal_skills.glob("*/SKILL.md"))
    assert (
        subprocess.run(
            [docker, "container", "inspect", container_name],
            check=False,
            capture_output=True,
        ).returncode
        != 0
    )

    try:
        installed = subprocess.run(
            [*common, "install"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=300,
        )
        assert installed.returncode == 0, installed.stderr
        assert runtime.is_dir()
        assert personal_skills.is_dir()
        assert list(personal_skills.glob("*/SKILL.md"))

        started = subprocess.run(
            [*common, "start"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )
        assert started.returncode == 0, started.stderr
        added = subprocess.run(
            [
                *common,
                "target",
                "add",
                "--root",
                str(repository),
                "--mode",
                "read-only",
            ],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )
        assert added.returncode == 0, added.stderr
        mounts = (
            (runtime / "container-state" / "mounts.tsv")
            .read_text(encoding="utf-8")
            .splitlines()
        )
        assert len(mounts) == 1
        assert mounts[0].split("\t")[2] == str(repository.resolve())

        version = subprocess.run(
            [str(repository / "tools" / "bin" / "agent-canon"), "--version"],
            check=False,
            capture_output=True,
            text=True,
            env={
                **environment,
                "AGENT_CANON_CONTROL_PARENT_ROOT": str(home),
            },
            timeout=120,
        )
        assert version.returncode == 0, version.stderr
        assert version.stdout.strip()

        repeated_install = subprocess.run(
            [*common, "install"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=300,
        )
        assert repeated_install.returncode == 0, repeated_install.stderr
        repeated_add = subprocess.run(
            [
                *common,
                "target",
                "add",
                "--root",
                str(repository),
                "--mode",
                "read-only",
            ],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )
        assert repeated_add.returncode == 0, repeated_add.stderr
        assert '"code":"target_unchanged"' in repeated_add.stdout
        assert (
            len(
                (runtime / "container-state" / "mounts.tsv")
                .read_text(encoding="utf-8")
                .splitlines()
            )
            == 1
        )
    finally:
        subprocess.run(
            [*common, "uninstall"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
            timeout=120,
        )


def test_missing_docker_is_typed_without_host_python(tmp_path: Path) -> None:
    """A missing Docker executable remains a host-adapter diagnostic."""
    control = tmp_path / "control"
    control.mkdir()
    completed = subprocess.run(
        [
            str(BOOTSTRAP),
            "--control-parent-root",
            str(control),
            "install",
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "AGENT_CANON_DOCKER": str(tmp_path / "missing-docker"),
        },
    )
    assert completed.returncode == 2
    receipt = json.loads(completed.stderr)
    assert receipt["code"] == "runtime_unavailable"


def test_shared_control_projection_is_reused_across_source_checkouts(
    tmp_path: Path,
) -> None:
    """A shared resident keeps one host projection when invoked from a worktree."""
    control = tmp_path / "home"
    topic = tmp_path / "topic"
    control.mkdir()
    topic.mkdir()
    control_runtime = control / ".runtime"
    (control_runtime / "host-state").mkdir(parents=True)
    (control_runtime / "container-state").mkdir()
    (control_runtime / "host-state" / "active-image.tsv").write_text(
        "schema\tagent-canon.active-image.v1\n"
        "image-ref\tagent-canon-tools:active\n"
        "image-id\tsha256:" + "a" * 64 + "\n",
        encoding="utf-8",
    )
    (control_runtime / "container-state" / "mounts.tsv").write_text(
        "", encoding="utf-8"
    )
    # A topic checkout may retain stale local state; the named resident's
    # named-volume projection remains the sole authority for this invocation.
    topic_runtime = topic / ".runtime"
    (topic_runtime / "host-state").mkdir(parents=True)
    (topic_runtime / "container-state").mkdir()
    (topic_runtime / "host-state" / "active-image.tsv").write_text(
        "schema\tagent-canon.active-image.v1\n"
        "image-ref\tstale-topic-image\n"
        "image-id\tsha256:" + "b" * 64 + "\n",
        encoding="utf-8",
    )
    (topic_runtime / "container-state" / "mounts.tsv").write_text(
        "target\tstale\t/stale\t/targets/stale\tread-only\n",
        encoding="utf-8",
    )
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    state_volume_source = (
        f"/var/lib/docker/volumes/agent-canon-runtime-{control_digest}/_data"
    )
    fake_docker = tmp_path / "docker"
    fake_docker.write_text(
        "#!/usr/bin/env bash\n"
        "set -eu\n"
        'if [[ "$1:$2" == container:inspect ]]; then\n'
        '  format="${4:-}"\n'
        "  if [[ \"$format\" == *Id* ]]; then printf '%s\\n' container-live; fi\n"
        '  case "$format" in\n'
        "    '{{.Id}}') printf '%s\\n' container-live ;;\n"
        "    *io.agent-canon.runtime*) printf '%s\\n' shared-v1 ;;\n"
        f"    *io.agent-canon.control-root-digest*) printf '%s\\n' {control_digest!r} ;;\n"
        f"    *Mounts*) printf '%s\\t%s\\n' {state_volume_source!r} /var/lib/agent-canon ;;\n"
        "    *State.Running*) printf '%s\\n' false ;;\n"
        "    *State.Health*) printf '%s\\n' absent ;;\n"
        "  esac\n"
        "  exit 0\n"
        "fi\n",
        encoding="utf-8",
    )
    fake_docker.chmod(0o755)

    completed = subprocess.run(
        [
            str(BOOTSTRAP),
            "--repository-root",
            str(topic),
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
            "AGENT_CANON_DOCKER": str(fake_docker),
        },
    )

    assert completed.returncode == 0, completed.stderr
    receipt = json.loads(completed.stdout)
    assert receipt["runtime_root"] == str(control_runtime)
    assert (topic_runtime / "host-state" / "active-image.tsv").is_file()
    assert (
        (topic_runtime / "container-state" / "mounts.tsv")
        .read_text(encoding="utf-8")
        .startswith("target\tstale\t")
    )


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


def test_malicious_docker_environment_is_not_sourced(tmp_path: Path) -> None:
    """Environment values remain data and cannot execute shell substitutions."""
    control = tmp_path / "control"
    marker = tmp_path / "executed"
    control.mkdir()
    completed = subprocess.run(
        [
            str(BOOTSTRAP),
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
            "AGENT_CANON_DOCKER": f"$(touch {marker})",
        },
    )
    assert completed.returncode == 2
    assert json.loads(completed.stderr)["code"] == "runtime_unavailable"
    assert not marker.exists()


def test_container_controller_status_never_requires_docker(tmp_path: Path) -> None:
    """Container control state operations do not reach Docker lifecycle code."""
    control = tmp_path / "control"
    control.mkdir()
    (control / "runtime").mkdir()
    completed = subprocess.run(
        [
            str(ROOT / "tools/bin/agent-canon"),
            "bootstrap-runtime",
            "--repository-root",
            str(ROOT),
            "--control-parent-root",
            str(control),
            "--runtime-root",
            str(control / "runtime"),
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
    assert completed.returncode == 0, completed.stderr
    assert json.loads(completed.stdout)["operation"] == "status"


def test_scheduler_template_invokes_shell_bootstrap() -> None:
    """Generated systemd units keep the shell boundary as their entrypoint."""
    text = (
        ROOT / "bootstrap/host/scheduler/systemd/user/agent-canon-sync.service.in"
    ).read_text(encoding="utf-8")
    assert "ExecStart=@BOOTSTRAP@" in text
    assert "sync --install-root @INSTALL_ROOT@" in text
    assert "python3" not in text


def test_rollback_validates_current_mounts_before_previous_plan() -> None:
    """Current resident readback is bound to the live manifest before swap."""
    text = ADAPTER.read_text(encoding="utf-8")
    rollback = text.split("_agent_canon_rollback_locked() {", 1)[1].split(
        "\nbootstrap_host_entrypoint() {", 1
    )[0]
    assert (
        '_agent_canon_validate_existing_container "$rollback_container" \\' in rollback
    )
    assert '"$AGENT_CANON_STATE_ROOT/mounts.tsv"' in rollback
    assert rollback.index('"$AGENT_CANON_STATE_ROOT/mounts.tsv"') < rollback.index(
        '"$AGENT_CANON_DOCKER_CMD" stop --time 10 "$rollback_container"'
    )
    assert "AGENT_CANON_RESTORE_IMAGE_ID=$rollback_image_id" in rollback
    assert rollback.index(
        '_agent_canon_run_controller "$rollback_candidate" rollback'
    ) > rollback.index("rollback_candidate=$(_agent_canon_ensure_container)")


def test_sync_never_projects_links_from_staging() -> None:
    """Sync updates live source and projects links only after image replacement."""
    text = ADAPTER.read_text(encoding="utf-8")
    sync = text.split("_agent_canon_sync_operation() (", 1)[1].split(
        "_agent_canon_scheduler_locked enable", 1
    )[0]
    source_transition = text.split("_agent_canon_advance_source() {", 1)[1].split(
        "_agent_canon_sync_operation() (", 1
    )[0]
    assert '_agent_canon_advance_source "$install_root"' in sync
    assert 'git -C "$install_root" fetch origin main' in source_transition
    assert (
        'git -C "$install_root" checkout --force -B main FETCH_HEAD'
        in source_transition
    )
    assert "_agent_canon_source_sync_write success" in source_transition
    assert '_agent_canon_image ""' in sync
    assert "_agent_canon_replace_resident_locked" in sync
    assert "source-staging" not in sync
    assert "git clone" not in sync
    assert 'git -C "$install_root" merge' not in sync


@pytest.mark.parametrize("source_rc", [0, 2])
def test_scheduled_sync_attempts_pending_archives_after_source_or_pull_failure(
    tmp_path: Path, source_rc: int
) -> None:
    """Sync retains the active resident when the candidate pull is deferred."""
    install = tmp_path / "agent-canon"
    archive_cli = install / "tools/bin/agent-canon"
    archive_cli.parent.mkdir(parents=True)
    archive_cli.write_text(
        "#!/usr/bin/env bash\n"
        "if [[ ${1:-} == --version ]]; then exit 0; fi\n"
        f"printf 'hook\\n' >> {str(tmp_path / 'phases.txt')!r}\n",
        encoding="utf-8",
    )
    archive_cli.chmod(0o755)
    runtime = tmp_path / ".runtime"
    runtime.mkdir()
    phases = tmp_path / "phases.txt"
    script = f"""
source {str(ADAPTER)!r}
_agent_canon_advance_source() {{ printf 'source\\n' >> {str(phases)!r}; return {source_rc}; }}
_agent_canon_image_reference() {{ AGENT_CANON_IMAGE_REF=candidate; }}
fake_docker() {{
  if [[ "$1" == pull ]]; then printf 'candidate-pull\\n' >> {str(phases)!r}; fi
  return 1
}}
_agent_canon_json_error() {{ return 2; }}
_agent_canon_container_name() {{ printf 'resident\\n'; }}
_agent_canon_use_active_image() {{ printf 'active-image\\n' >> {str(phases)!r}; return 0; }}
_agent_canon_ensure_container() {{ printf 'resident\\n'; }}
_agent_canon_init_state_volume() {{ printf 'volume-init\\n' >> {str(phases)!r}; return 0; }}
_agent_canon_volume_copy() {{
  case "$1:$2" in
    list:eval) printf 'eval-run\\n'; printf 'list\\n' >> {str(phases)!r} ;;
    export:eval) printf 'eval-export\\n' >> {str(phases)!r} ;;
  esac
}}
_agent_canon_archive_eval_sync() {{ printf 'eval-publish\\n' >> {str(phases)!r}; return 0; }}
_agent_canon_private_feedback_sync() {{ printf 'feedback\\n' >> {str(phases)!r}; return 0; }}
AGENT_CANON_REPOSITORY_ROOT={str(install)!r}
AGENT_CANON_NATIVE_BIN={str(archive_cli)!r}
AGENT_CANON_RUNTIME_ROOT={str(runtime)!r}
AGENT_CANON_STATE_ROOT={str(runtime / "container-state")!r}
AGENT_CANON_PRIVATE_LOG_ROOT={str(tmp_path / "agent-canon-log")!r}
AGENT_CANON_DOCKER_CMD=fake_docker
command_args=(sync --install-root {str(install)!r})
_agent_canon_sync_operation
"""
    result = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert result.returncode == source_rc
    if source_rc == 0:
        assert json.loads(result.stderr)["code"] == "source_image_deferred"
        assert result.stdout == ""
    assert phases.read_text(encoding="utf-8").splitlines() == [
        "source",
        *(["candidate-pull"] if source_rc == 0 else []),
        "hook",
        "active-image",
        "volume-init",
        "list",
        "eval-export",
        "eval-publish",
        "feedback",
    ]


def test_target_generation_uses_reversible_shared_rollback_plan() -> None:
    """Target-only generations keep the same host rollback protocol."""
    controller = (
        ROOT / "tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs"
    ).read_text(encoding="utf-8")
    assert controller.count("self.materialize_rollback_plan(&state)?") >= 2
    assert '"image_ref": image.get("tag")' in controller
    rollback = (
        ADAPTER.read_text(encoding="utf-8")
        .split("_agent_canon_rollback_locked() {", 1)[1]
        .split("\nbootstrap_host_entrypoint() {", 1)[0]
    )
    assert 'rm -f -- "$AGENT_CANON_STATE_ROOT/rollback-plan.tsv"' not in rollback
    assert "AGENT_CANON_CURRENT_IMAGE_REF=$current_image_ref" in rollback


def test_active_image_state_owns_ordinary_route_selection() -> None:
    """Ordinary routes consume the persisted exact resident image identity."""
    text = ADAPTER.read_text(encoding="utf-8")
    assert "active-image.tsv" in text
    assert "_agent_canon_write_active_image" in text
    assert "_agent_canon_read_active_image" in text
    assert "_agent_canon_record_active_container" in text
    assert text.count("_agent_canon_record_active_container") >= 3
    ordinary = text.split("    exec|tool)", 1)[1].split(
        "    install|update|start|stop|rollback|uninstall|target|template|task|gc|eval)",
        1,
    )[0]
    route = text.split("_agent_canon_exec_tool_route_locked() {", 1)[1].split(
        "\n}\n", 1
    )[0]
    assert "_agent_canon_with_replacement_lock --shared" in ordinary
    assert (
        route.index("_agent_canon_use_active_image")
        < route.index("_agent_canon_ensure_container")
        < route.index("_agent_canon_container_exec")
    )
    assert '_agent_canon_image "$image_ref"' not in ordinary
    assert "AGENT_CANON_EXPECTED_IMAGE_ID=$candidate_image_id" in text
    assert "AGENT_CANON_EXPECTED_IMAGE_ID=$rollback_image_id" in text
    assert "AGENT_CANON_RUNTIME_ROOT/host-state/active-image.tsv" in text
    assert (
        "host-state"
        not in text.split('"$AGENT_CANON_DOCKER_CMD" create', 1)[1].split(
            '"$AGENT_CANON_IMAGE_REF"', 1
        )[0]
    )
    assert "AGENT_CANON_RUNTIME_ROOT/host-state" in text
    assert "_agent_canon_migrate_active_image" in text


def test_archive_and_codex_crossings_are_host_owned() -> None:
    """Resident routes produce requests; host owns archive and Codex launch."""
    text = ADAPTER.read_text(encoding="utf-8")
    eval_archive = text.split("_agent_canon_archive_eval_sync()", 1)[1].split(
        "_agent_canon_remove_global_links()", 1
    )[0]
    assert "_agent_canon_private_feedback_sync" in text
    assert "_agent_canon_private_feedback_identity" in text
    assert "private_feedback.py" not in text
    assert 'source-identity --mode "$mode" --remote "$remote"' in text
    assert "urlsplit" not in text
    assert (
        'source_identity=$(_agent_canon_private_feedback_identity "$container" "$source_remote" source)'
        in text
    )
    assert (
        'remote_normalized=$(_agent_canon_private_feedback_identity "$container" "$remote" remote)'
        in text
    )
    assert (
        'configured_normalized=$(_agent_canon_private_feedback_identity "$container" "$configured" remote)'
        in text
    )
    assert 'remote_normalized" == "$configured_normalized"' in text
    assert (
        'if [[ "$mode" == source && -n "${AGENT_CANON_SOURCE_REPOSITORY_ID:-}" ]]'
        in text
    )
    assert (
        'identity_args+=(--repository-id "$AGENT_CANON_SOURCE_REPOSITORY_ID")' in text
    )
    assert 'git -C "$log_root" merge --ff-only "origin/$branch"' in text
    assert "runtime-log-archive-git" in text
    assert '--archive-root "$AGENT_CANON_PRIVATE_LOG_ROOT"' in eval_archive
    assert eval_archive.index(
        '--archive-root "$AGENT_CANON_PRIVATE_LOG_ROOT"'
    ) < eval_archive.index("archive-eval --spool-root")
    assert "AGENT_CANON_CODEX" in text
    assert "AGENT_CANON_CODEX_SESSION_ROOT" in text
    assert 'CODEX_HOME="$AGENT_CANON_STATE_ROOT/codex-home"' in text
    assert 'AGENT_CANON_PROJECT_ROOT="$codex_project"' in text
    assert "AGENT_CANON_HOST_INSTALL_ROOT=$AGENT_CANON_REPOSITORY_ROOT" in text
    assert '_agent_canon_run_controller "$codex_container" codex prepare' in text
    assert "_agent_canon_sync_personal_skill_view" not in text
    assert "skill-projection" not in text
    assert '"$codex_executable" --project-root "$codex_project"' in text
    exec_tool_route = text.split("    exec|tool)", 1)[1].split(
        "    install|update|start|stop|rollback|uninstall|target|template|task|gc|eval)",
        1,
    )[0]
    assert "if ((exec_tool_rc == 0))" in exec_tool_route
    assert "_agent_canon_private_feedback_sync_current_locked" in exec_tool_route
    controller = (
        ROOT / "tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs"
    ).read_text(encoding="utf-8")
    assert '"source-identity"' in controller
    assert "normalize_remote" in controller
    assert "runtime_log_archive_git" not in controller
    assert "_host_private_feedback_sync" not in controller
    eval_sync_prepare = controller.split("fn eval_sync_prepare(", 1)[1].split(
        "fn eval_collect(", 1
    )[0]
    assert "runtime_log_archive_git" not in eval_sync_prepare
    assert '"host_archive_requested"' in eval_sync_prepare


def test_forced_rollback_recovery_failure_retains_mounted_backup(
    tmp_path: Path,
) -> None:
    """A failed state/readback recovery leaves its mounted manifest evidence."""
    repository = tmp_path / "repository"
    repository.mkdir()
    (repository / "bootstrap").symlink_to(ROOT / "bootstrap", target_is_directory=True)
    control = tmp_path / "control"
    control.mkdir()
    fake_docker = tmp_path / "docker"
    fake_docker.write_text(
        """#!/usr/bin/env bash
set -eu
if [[ "$1:$2" == container:inspect ]]; then
  if [[ "$4" == *Config.Image* ]]; then printf 'current-ref\\n'; else printf 'true\\n'; fi
elif [[ "$1:$2" == image:inspect ]]; then
  printf 'sha256:current-image-1234567890\\n'
fi
""",
        encoding="utf-8",
    )
    fake_docker.chmod(0o755)
    script = r"""
set -eu
source "$1/bootstrap/host/lifecycle/entrypoint.sh"
_agent_canon_validate_existing_container() { :; }
_agent_canon_use_active_image() {
  AGENT_CANON_IMAGE_REF=current-ref
  AGENT_CANON_ACTIVE_IMAGE_ID=sha256:current-image-1234567890
  AGENT_CANON_EXPECTED_IMAGE_ID=$AGENT_CANON_ACTIVE_IMAGE_ID
  export AGENT_CANON_IMAGE_REF AGENT_CANON_ACTIVE_IMAGE_ID AGENT_CANON_EXPECTED_IMAGE_ID
}
_agent_canon_read_rollback_plan() {
  AGENT_CANON_ROLLBACK_IMAGE_ID=sha256:previous-image-0987654321
  AGENT_CANON_ROLLBACK_IMAGE_REF=sha256:previous-image-0987654321
  AGENT_CANON_ROLLBACK_MOUNTS_FILE="$AGENT_CANON_STATE_ROOT/rollback-mounts.tsv"
  : > "$AGENT_CANON_ROLLBACK_MOUNTS_FILE"
  export AGENT_CANON_ROLLBACK_IMAGE_ID AGENT_CANON_ROLLBACK_IMAGE_REF AGENT_CANON_ROLLBACK_MOUNTS_FILE
}
_agent_canon_ensure_container() { printf 'rollback-candidate\n'; }
_agent_canon_run_controller() {
  [[ "$2" != rollback ]]
}
_agent_canon_restore_candidate_failure() {
  backup_name=${AGENT_CANON_RESTORE_TARGETS_FILE##*/}
  [[ -f "$AGENT_CANON_STATE_ROOT/$backup_name" ]]
  return 1
}
bootstrap_host_entrypoint "$1" \
  --control-parent-root "$2" rollback
"""
    completed = subprocess.run(
        [
            "bash",
            "-c",
            script,
            "bootstrap-test",
            str(repository),
            str(control),
        ],
        check=False,
        capture_output=True,
        text=True,
        env={
            **os.environ,
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "AGENT_CANON_DOCKER": str(fake_docker),
        },
    )
    assert completed.returncode == 2
    assert json.loads(completed.stderr)["code"] == "rollback_failed"
    backups = list(
        (control / ".runtime" / "container-state").glob(".rollback-current-mounts.*")
    )
    assert len(backups) == 1
    assert backups[0].read_bytes() == b""


@pytest.mark.skipif(
    shutil.which("docker") is None
    or os.environ.get("AGENT_CANON_RUN_REAL_DOCKER_TESTS") != "1",
    reason="opt-in real Docker bootstrap test",
)
def test_real_resident_codex_projection_is_host_readable(tmp_path: Path) -> None:
    """Resident preparation leaves host-live links usable by host Codex."""
    control = tmp_path / "control"
    effective_runtime = control / ".runtime"
    project = tmp_path / "project"
    target_a = tmp_path / "target-a"
    target_b = tmp_path / "target-b"
    control.mkdir()
    project.mkdir()
    target_a.mkdir()
    target_b.mkdir()
    source_root = ROOT.resolve()
    control_digest = hashlib.sha256(str(control.resolve()).encode("utf-8")).hexdigest()
    container_name = f"agent-canon-tools-{control_digest[:16]}"
    environment = os.environ.copy()
    environment.update(
        {
            "AGENT_CANON_FORCE_BUILD": "1",
            "XDG_CONFIG_HOME": str(tmp_path / "xdg-config"),
        }
    )
    common = [
        str(BOOTSTRAP),
        "--repository-root",
        str(source_root),
        "--control-parent-root",
        str(control),
    ]
    try:
        installed = subprocess.run(
            [*common, "install"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert installed.returncode == 0, installed.stderr
        prepared = subprocess.run(
            [*common, "codex", "prepare"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert prepared.returncode == 0, prepared.stderr
        codex_home = effective_runtime / "container-state" / "codex-home"
        manifest = json.loads(
            (codex_home / "manifest.json").read_text(encoding="utf-8")
        )
        assert manifest["source_root"] == str(source_root)
        managed = manifest["links"]
        assert managed
        shell_destinations = {}
        for line in ADAPTER.read_text(encoding="utf-8").splitlines():
            key, separator, value = line.partition("=")
            if separator and key in {
                "AGENT_CANON_CODEX_HOME_DESTINATION",
                "AGENT_CANON_RUNTIME_DESTINATION",
            }:
                shell_destinations[key] = value
        codex_container_home = shell_destinations["AGENT_CANON_CODEX_HOME_DESTINATION"]
        container_runtime_root = shell_destinations["AGENT_CANON_RUNTIME_DESTINATION"]
        for entry in managed:
            target = codex_home / Path(entry["target"]).relative_to(
                codex_container_home
            )
            source = Path(entry["source"])
            assert target.is_symlink()
            assert source.exists()
            assert target.resolve() == source.resolve()

        active_image = effective_runtime / "host-state" / "active-image.tsv"
        resident_host_state = subprocess.run(
            [
                "docker",
                "exec",
                container_name,
                "test",
                "!",
                "-e",
                f"{container_runtime_root}/host-state/active-image.tsv",
            ],
            check=False,
            capture_output=True,
            text=True,
        )
        assert resident_host_state.returncode == 0, resident_host_state.stderr
        forged_state = effective_runtime / "container-state" / "active-image.tsv"
        active_image.unlink()
        forged_state.write_text(
            "schema\tagent-canon.active-image.v1\n"
            "image-ref\tforged\n"
            "image-id\tsha256:forged\n",
            encoding="utf-8",
        )
        migrated_update = subprocess.run(
            [*common, "update"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert migrated_update.returncode == 0, migrated_update.stderr
        assert active_image.is_file()
        active_after_update = active_image.read_bytes()
        active_image.unlink()
        migrated_stop = subprocess.run(
            [*common, "stop"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert migrated_stop.returncode == 0, migrated_stop.stderr
        assert active_image.is_file()
        restarted = subprocess.run(
            [*common, "start"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert restarted.returncode == 0, restarted.stderr
        assert active_image.read_bytes() == active_after_update
        active_before = active_image.read_bytes()
        for target in (target_a, target_b):
            added = subprocess.run(
                [
                    *common,
                    "target",
                    "add",
                    "--root",
                    str(target),
                    "--mode",
                    "read-only",
                ],
                check=False,
                capture_output=True,
                text=True,
                env=environment,
            )
            assert added.returncode == 0, added.stderr
        rolled_back = subprocess.run(
            [*common, "rollback"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert rolled_back.returncode == 0, rolled_back.stderr
        active_after = {
            key: value
            for key, value in (
                line.split("\t", 1)
                for line in active_image.read_text(encoding="utf-8").splitlines()
            )
        }
        before_values = {
            key: value
            for key, value in (
                line.split("\t", 1)
                for line in active_before.decode("utf-8").splitlines()
            )
        }
        assert active_after["image-id"] == before_values["image-id"]
        actual_ref = subprocess.run(
            ["docker", "inspect", "--format", "{{.Config.Image}}", container_name],
            check=True,
            capture_output=True,
            text=True,
        ).stdout.strip()
        assert active_after["image-ref"] == actual_ref
        active_snapshot = active_image.read_bytes()
        mounts_after_rollback = (
            effective_runtime / "container-state" / "mounts.tsv"
        ).read_text(encoding="utf-8")
        target_a_digest = hashlib.sha256(
            str(target_a.resolve()).encode("utf-8")
        ).hexdigest()
        target_b_digest = hashlib.sha256(
            str(target_b.resolve()).encode("utf-8")
        ).hexdigest()
        assert f"target\t{target_a_digest}\t" in mounts_after_rollback
        assert f"target\t{target_b_digest}\t" not in mounts_after_rollback
        toggled = subprocess.run(
            [*common, "rollback"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        assert toggled.returncode == 0, toggled.stderr
        mounts_after_toggle = (
            effective_runtime / "container-state" / "mounts.tsv"
        ).read_text(encoding="utf-8")
        assert f"target\t{target_a_digest}\t" in mounts_after_toggle
        assert f"target\t{target_b_digest}\t" in mounts_after_toggle
        active_snapshot = active_image.read_bytes()
        for command in (
            [*common, "start"],
            [*common, "status"],
            [
                *common,
                "tool",
                "run",
                "--root",
                str(target_a),
                "route",
                "--",
                "--list",
            ],
            [*common, "codex", "prepare"],
        ):
            checked = subprocess.run(
                command,
                check=False,
                capture_output=True,
                text=True,
                env=environment,
            )
            assert checked.returncode == 0, f"command={command!r}: {checked.stderr}"
            assert active_image.read_bytes() == active_snapshot

        stub = tmp_path / "codex-stub"
        stub.write_text(
            "\n".join(
                [
                    "#!/usr/bin/env bash",
                    "set -eu",
                    'test -f "$CODEX_HOME/config.toml"',
                    'test -f "$CODEX_HOME/agents/worker.toml"',
                    'test -f "$CODEX_HOME/skills/agent-canon/agent-orchestration/SKILL.md"',
                    'test -s "$CODEX_HOME/config.toml"',
                    'test -s "$CODEX_HOME/agents/worker.toml"',
                    'test -s "$CODEX_HOME/skills/agent-canon/agent-orchestration/SKILL.md"',
                    'printf "%s\\n" "$AGENT_CANON_PROJECT_ROOT" > "$CODEX_HOME/host-stub-project"',
                ]
            )
            + "\n",
            encoding="utf-8",
        )
        stub.chmod(0o755)
        launched = subprocess.run(
            [*common, "codex", "launch", "--project-root", str(project)],
            check=False,
            capture_output=True,
            text=True,
            env={
                **environment,
                "AGENT_CANON_FORCE_BUILD": "0",
                "AGENT_CANON_CODEX": str(stub),
            },
        )
        assert launched.returncode == 0, launched.stderr
        assert (codex_home / "host-stub-project").read_text(
            encoding="utf-8"
        ).strip() == str(project)
    finally:
        subprocess.run(
            [*common, "uninstall"],
            check=False,
            capture_output=True,
            text=True,
            env=environment,
        )
        control_digest = hashlib.sha256(
            str(control.resolve()).encode("utf-8")
        ).hexdigest()
        container = f"agent-canon-tools-{control_digest[:16]}"
        subprocess.run(
            ["docker", "rm", "-f", container], check=False, capture_output=True
        )
        image_ids = subprocess.run(
            [
                "docker",
                "image",
                "ls",
                "--filter",
                f"label=io.agent-canon.control-root-digest={control_digest}",
                "--format",
                "{{.ID}}",
            ],
            check=False,
            capture_output=True,
            text=True,
        ).stdout.splitlines()
        for image_id in image_ids:
            subprocess.run(
                ["docker", "image", "rm", image_id], check=False, capture_output=True
            )


def test_public_install_failure_is_terminal_before_follow_on_target(
    tmp_path: Path,
) -> None:
    """A typed install failure cannot fall through to start or target add."""
    repository = tmp_path / "agent-canon"
    control = tmp_path / "control"
    marker = tmp_path / "phases"
    foreign = tmp_path / "foreign-resource"
    repository.mkdir()
    control.mkdir()
    foreign.write_text("foreign\n", encoding="utf-8")
    source_head = "0" * 40
    script = f"""
source {str(ADAPTER)!r}
_agent_canon_sync_operation() {{
  printf 'up_to_date\\t{source_head}\\t{source_head}\\torigin\\n'
}}
_agent_canon_prepare_host_runtime() {{
  AGENT_CANON_STATE_ROOT="$AGENT_CANON_RUNTIME_ROOT/container-state"
  export AGENT_CANON_STATE_ROOT
  mkdir -p "$AGENT_CANON_RUNTIME_ROOT/host-state" "$AGENT_CANON_STATE_ROOT"
}}
_agent_canon_source_sync_write() {{ :; }}
_agent_canon_install_locked() {{
  printf '%s\\n' install >> {str(marker)!r}
  _agent_canon_json_error install_probe_failed "install transaction failed"
  printf '%s\\n' late-install >> {str(marker)!r}
}}
AGENT_CANON_DOCKER=/bin/false
export AGENT_CANON_DOCKER
set -e
bootstrap_host_entrypoint {str(repository)!r} \\
  --control-parent-root {str(control)!r} install
printf '%s\\n' start >> {str(marker)!r}
printf '%s\\n' target-add >> {str(marker)!r}
"""
    completed = subprocess.run(
        ["bash", "-c", script], check=False, capture_output=True, text=True
    )
    assert completed.returncode == 2
    assert completed.stderr.count('"code":"install_probe_failed"') == 1
    assert marker.read_text(encoding="utf-8").splitlines() == ["install"]
    assert foreign.read_text(encoding="utf-8") == "foreign\n"
