"""Canonical source docs must not be confused with generated runtime directories."""

# @dependency-start
# contract test
# responsibility Verifies local link boundaries and native lychee exclusions.
# upstream implementation ../../tools/validation/documentation/config/lychee.toml configured source selection
# @dependency-end

import os
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
CONFIG = ROOT / "tools/validation/documentation/config/lychee.toml"


def _native_cli() -> str:
    selected_cli = os.environ.get("AGENT_CANON_CLI")
    if not selected_cli:
        raise RuntimeError("AGENT_CANON_CLI must select the current native executable")
    return selected_cli


def _prepare_docs_root(tmp_path: Path) -> Path:
    root = tmp_path / "consumer repository with spaces"
    root.mkdir()
    return root


@pytest.mark.parametrize(
    "relative,checked",
    [
        ("documents/runtime/source.md", True),
        ("documents/targeting.md", True),
        (".runtime/generated.md", False),
    ],
)
def test_native_link_filter_selects_directory_components(tmp_path, relative, checked):
    source = tmp_path / relative
    source.parent.mkdir(parents=True)
    source.write_text("# Fixture\n\n[Missing](missing.md)\n", encoding="utf-8")
    actual = subprocess.run(
        ["lychee", "--config", str(CONFIG), "--hidden", "--no-ignore", "./" + relative],
        cwd=tmp_path,
        capture_output=True,
        text=True,
        check=False,
    )
    assert (actual.returncode != 0) is checked, actual.stdout + actual.stderr
    if checked:
        assert "missing.md" in actual.stdout + actual.stderr


def test_consumer_links_checks_tracked_markdown_and_rejects_external_file_targets(
    tmp_path: Path,
) -> None:
    root = _prepare_docs_root(tmp_path)
    (tmp_path / "outside.txt").write_text("outside the project\n", encoding="utf-8")
    (root / "local.txt").write_text("inside the project\n", encoding="utf-8")
    readme = root / "README.md"
    readme.write_text("# Project\n\n[Local](local.txt)\n", encoding="utf-8")
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    subprocess.run(["git", "add", "README.md", "local.txt"], cwd=root, check=True)
    args = [_native_cli(), "docs", "links", "--root", str(root), "--consumer"]
    valid = subprocess.run(args, text=True, capture_output=True, check=False)
    assert valid.returncode == 0, valid.stdout + valid.stderr

    for target in ("../outside.txt", "FILE://local/outside.txt"):
        readme.write_text(f"# Project\n\n[Outside]({target})\n", encoding="utf-8")
        outside = subprocess.run(args, text=True, capture_output=True, check=False)
        assert outside.returncode != 0
        assert (
            f"local Markdown link must resolve within the repository: {target}"
            in outside.stdout + outside.stderr
        )
