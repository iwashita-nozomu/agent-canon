"""Static contract checks for the shared AgentCanon tool image."""

# @dependency-start
# contract test
# responsibility Verifies the shared tool image boundary, runtime invariants, and LSP/Rust scope.
# upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared tool image contract
# upstream implementation ../../bootstrap/container/image/Dockerfile image definition
# upstream implementation ../../bootstrap/container/lifecycle/entrypoint.sh health and dispatch entrypoint
# upstream implementation ../../bootstrap/container/image/dependencies.toml typed image capabilities
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/environment_dependencies.rs canonical Cargo snapshot digest owner
# @dependency-end

from __future__ import annotations

import re
import stat
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTAINER = ROOT / "bootstrap" / "container"
DOCKERFILE = CONTAINER / "image" / "Dockerfile"
ENTRYPOINT = CONTAINER / "lifecycle" / "entrypoint.sh"
WRAPPER = CONTAINER / "dispatch" / "tool-wrapper.sh"
ROOT_DOCKERIGNORE = ROOT / ".dockerignore"
IMAGE_DIGEST = CONTAINER / "image" / "digest.sh"


def test_dockerfile_is_digest_pinned_without_agentcanon_user_policy() -> None:
    text = DOCKERFILE.read_text(encoding="utf-8")
    assert "FROM node:" not in text
    assert re.search(r"^FROM ubuntu:\d+\.\d+@sha256:[0-9a-f]{64}$", text, re.MULTILINE)
    assert "AGENT_CANON_RUNTIME_UID" not in text
    assert "AGENT_CANON_RUNTIME_GID" not in text
    assert "USER agentcanon" not in text
    assert 'ENTRYPOINT ["/usr/local/bin/agent-canon-container-entrypoint"]' in text
    assert 'CMD ["resident"]' in text
    assert "rootless" not in text.lower()
    digests = re.findall(r"@sha256:([0-9a-f]{64})(?:\s|$)", text, re.MULTILINE)
    assert len(digests) == 1
    assert "--mount=type=bind,source=.,target=/src,readonly" not in text
    assert text.count("apt-get update") == 1
    assert not re.search(r"\b(?:nodejs|npm)=[0-9]", text)
    assert "PUPPETEER_CACHE_DIR=/usr/local/share/agent-canon/puppeteer" in text
    assert "PUPPETEER_CHROME_SKIP_DOWNLOAD=true" in text
    assert "apt-get purge" in text
    assert "materialize" not in text
    assert "AGENT_CANON_SOURCE_ROOT=/opt/agent-canon/source" in text
    assert "AGENT_CANON_CACHE_ROOT=/var/lib/agent-canon/cache" in text
    assert "CARGO_TARGET_DIR=/var/lib/agent-canon/cache/cargo-target" in text
    assert "test -x" not in text
    assert "command -v" not in text
    assert "HEALTHCHECK" in text
    assert "COPY --from=" not in text
    assert "/.devcontainer/" not in text


def test_image_digest_tracks_tool_sources_and_ignores_unmounted_docs(
    tmp_path: Path,
) -> None:
    dockerfile = tmp_path / DOCKERFILE.relative_to(ROOT)
    dockerfile.parent.mkdir(parents=True)
    dockerfile.write_bytes(DOCKERFILE.read_bytes())
    tool = tmp_path / "tools" / "example.rs"
    tool.parent.mkdir()
    tool.write_text("fn main() {}\n", encoding="utf-8")

    def commit_and_digest() -> str:
        subprocess.run(["git", "add", "."], cwd=tmp_path, check=True)
        subprocess.run(
            [
                "git",
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.org",
                "commit",
                "-qm",
                "fixture",
            ],
            cwd=tmp_path,
            check=True,
        )
        return subprocess.check_output(
            ["bash", str(IMAGE_DIGEST), str(tmp_path)], text=True
        ).strip()

    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    original = commit_and_digest()
    tool.write_text('fn main() { println!("updated"); }\n', encoding="utf-8")
    updated = commit_and_digest()
    assert updated != original
    (tmp_path / "notes.md").write_text("# Notes\n", encoding="utf-8")
    assert commit_and_digest() == updated


def test_dockerfile_does_not_pull_project_or_host_tooling() -> None:
    text = re.sub(
        r"--mount=type=bind,[^\s]+",
        "",
        DOCKERFILE.read_text(encoding="utf-8").lower(),
    )
    for forbidden in (
        "compose",
        "gpu",
        "codex-cli",
        "@openai/codex",
        "github cli",
        "sudo",
        "project_uid",
        "project_gid",
    ):
        assert forbidden not in text
    assert " git " in text


def test_entrypoint_is_executable_and_has_strict_health_dispatch() -> None:
    mode = ENTRYPOINT.stat().st_mode
    assert mode & stat.S_IXUSR
    assert mode & stat.S_IXGRP
    assert mode & stat.S_IXOTH
    text = ENTRYPOINT.read_text(encoding="utf-8")
    assert "set -euo pipefail" in text
    assert 'case "${1:-}" in' in text
    assert "health|--healthcheck)" in text
    assert '[[ "${uid}" == "0" ]]' not in text
    assert 'exec /usr/local/bin/agent-canon-tool "$@"' in text
    assert (
        "usage: $0 health | resident | activate | verify-tools | tool run <catalog-id> -- [args...]"
        in text
    )
    assert 'exec "$@"' not in text
    assert "sleep infinity" in text
    assert "resident)" in text
    assert "activate|compile)" in text
    assert "verify-tools)" in text
    subprocess.run(["bash", "-n", str(ENTRYPOINT)], check=True)


def test_entrypoint_rejects_untyped_command_and_accepts_typed_resident() -> None:
    rejected = subprocess.run(
        ["bash", str(ENTRYPOINT), "sleep", "infinity"],
        check=False,
        capture_output=True,
        text=True,
    )
    assert rejected.returncode == 64
    assert "resident" in rejected.stderr

    # Do not leave a test sleep process behind; timeout proves the resident
    # route entered its long-lived command and is terminated by the harness.
    resident = subprocess.run(
        ["timeout", "0.2", "bash", str(ENTRYPOINT), "resident"],
        check=False,
        capture_output=True,
        text=True,
    )
    assert resident.returncode == 124


def test_typed_tool_wrapper_rejects_arbitrary_dispatch() -> None:
    mode = WRAPPER.stat().st_mode
    assert mode & stat.S_IXUSR
    text = WRAPPER.read_text(encoding="utf-8")
    assert "tool" in text and "run" in text
    assert "tool_dispatch.py" not in text
    assert "/usr/local/bin/agent-canon" in text
    assert "--container-exec" in text
    assert "AGENT_CANON_EXECUTION_PLANE=tool-container" in text
    assert "--root /opt/agent-canon/source" in text
    assert "usage: agent-canon tool run" in text
    assert '[[ "${1:-}" != "tool" || "${2:-}" != "run" ]]' in text


def test_single_repository_dockerignore_is_deny_by_default() -> None:
    lines = [
        line.strip()
        for line in ROOT_DOCKERIGNORE.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]
    assert lines[0] == "**"
    assert "!bootstrap/container/**" in lines
    assert "tools/runtime/dispatch/agent-canon/target/**" in lines
    assert "**/__pycache__/**" in lines


def test_repository_root_dockerignore_exposes_every_copy_source() -> None:
    lines = {
        line.strip()
        for line in ROOT_DOCKERIGNORE.read_text(encoding="utf-8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }
    assert "**" in lines
    for source in (
        "!bootstrap/container/**",
        "!.codex/agents/**",
        "!eval/**",
        "!references/**",
        "!templates/**",
        "!tools/**",
        "!tools/runtime/dispatch/agent-canon/**",
    ):
        assert source in lines
    assert ".codex/personal/**" in lines
    assert not any(line.startswith("!.devcontainer") for line in lines)
