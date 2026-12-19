"""Independent CLI oracles for native skill-dependency graph generation."""

# @dependency-start
# contract test
# responsibility Verifies the public native graph writer and its external/source boundaries.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs owns graph construction, serialization, and writing
# upstream design ../../documents/design/skill-tool-invocation-graph.md owns graph identity and readback clauses
# @dependency-end

from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
from collections import Counter
from itertools import combinations
from pathlib import Path
from typing import Any

import yaml

PROJECT_ROOT = Path(__file__).resolve().parents[2]
GRAPH_SCHEMA = "agent_canon.skill_tool_invocation_graph.v2"


def _native_cli() -> str:
    selected = os.environ.get("AGENT_CANON_CLI")
    if not selected:
        raise RuntimeError("AGENT_CANON_CLI must select the current native executable")
    return selected


def _copy_graph_inputs(root: Path) -> None:
    for relative in (
        "agents/skills/catalog.yaml",
        "agents/skills/skill-dependencies.yaml",
        "agents/canonical/skills.md",
        "documents/design/skill-tool-invocation-graph.md",
    ):
        source = PROJECT_ROOT / relative
        target = root / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)


def _tree_snapshot(root: Path) -> dict[str, tuple[str, int]]:
    return {
        path.relative_to(root).as_posix(): (
            hashlib.sha256(path.read_bytes()).hexdigest(),
            path.stat().st_mode & 0o777,
        )
        for path in sorted(item for item in root.rglob("*") if item.is_file())
    }


def _run(
    root: Path,
    command: str,
    *arguments: str,
    env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            _native_cli(),
            "skill-dependency-map",
            command,
            "--root",
            str(root),
            *arguments,
        ],
        cwd=PROJECT_ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )


def _assert_graph_identity_projection(graph: dict[str, Any]) -> None:
    records = graph["identity_records"]
    assert isinstance(records, list)
    keys = {(record["kind"], record["id"]) for record in records}
    payloads = {
        (
            record["kind"],
            json.dumps(
                record["canonical_payload"],
                ensure_ascii=False,
                sort_keys=True,
                separators=(",", ":"),
            ),
        )
        for record in records
    }
    assert len(keys) == len(records)
    assert len(payloads) == len(records)
    records_by_id = {record["id"]: record for record in records}
    for field in ("skills", "phases", "commands", "tools", "capabilities"):
        for entry in graph[field]:
            expected = {"ref", "display_label"}
            if "order" in entry:
                expected.add("order")
            if field == "skills":
                expected.add("kind")
            assert set(entry) == expected
            reference = entry["ref"]
            assert records_by_id[reference["id"]]["digest"] == reference["digest"]
            assert "canonical_payload" not in entry
    for edge in graph["edges"]:
        for field in ("edge_ref", "source_ref", "target_ref"):
            reference = edge[field]
            assert records_by_id[reference["id"]]["digest"] == reference["digest"]


def test_graph_output_requires_an_explicit_external_runtime(tmp_path: Path) -> None:
    root = tmp_path / "source"
    root.mkdir()
    _copy_graph_inputs(root)
    before = _tree_snapshot(root)
    environment = os.environ.copy()
    environment.pop("AGENT_CANON_RUNTIME_ROOT", None)

    result = _run(root, "graph", env=environment)

    assert result.returncode == 2
    assert "runtime_root_required" in result.stderr
    assert _tree_snapshot(root) == before


def test_graph_writer_publishes_external_pair_without_changing_source(
    tmp_path: Path,
) -> None:
    root = tmp_path / "source"
    runtime = tmp_path / "runtime"
    root.mkdir()
    _copy_graph_inputs(root)
    before = _tree_snapshot(root)

    result = _run(root, "graph", "--runtime-root", str(runtime))

    output = result.stdout + result.stderr
    assert result.returncode == 0, output
    assert "SKILL_TOOL_INVOCATION_GRAPH=pass" in result.stdout
    markdown = runtime / "graphs/skill-dependency-graph.md"
    machine = runtime / "graphs/skill-dependency-graph.json"
    assert markdown.is_file()
    assert machine.is_file()
    graph = json.loads(machine.read_text(encoding="utf-8"))
    assert graph["schema"] == GRAPH_SCHEMA
    assert graph["skill_count"] == len(graph["skills"])
    assert graph["phases"] == []
    assert graph["commands"] == []
    assert graph["tools"] == []
    assert "capability:code-visualization:dependency_manifest_graph" in {
        item["ref"]["id"] for item in graph["capabilities"]
    }
    _assert_graph_identity_projection(graph)
    serialized = json.dumps(graph, ensure_ascii=False, separators=(",", ":"))
    assert str(root.resolve()) not in serialized
    assert "execution_argv" not in serialized
    mermaid = markdown.read_text(encoding="utf-8")
    assert mermaid.count("```mermaid") == 1
    assert "base64" not in mermaid.lower()
    assert _tree_snapshot(root) == before


def test_default_checks_do_not_need_any_generated_files(tmp_path: Path) -> None:
    _copy_graph_inputs(tmp_path)
    before = _tree_snapshot(tmp_path)
    result = _run(tmp_path, "check")
    assert result.returncode == 0, result.stdout + result.stderr
    assert "readback=in-memory" in result.stdout
    assert _tree_snapshot(tmp_path) == before


def test_rejects_explicit_output_in_source_checkout(tmp_path: Path) -> None:
    root = tmp_path / "source"
    _copy_graph_inputs(root)
    before = _tree_snapshot(root)
    result = _run(
        root,
        "graph",
        "--output",
        "graph.md",
        "--runtime-root",
        str(tmp_path / "runtime"),
    )
    assert result.returncode == 2
    assert _tree_snapshot(root) == before


def test_explicit_dependency_order_constraint_materializes_an_order_edge(
    tmp_path: Path,
) -> None:
    root = tmp_path / "source"
    runtime = tmp_path / "runtime"
    root.mkdir()
    _copy_graph_inputs(root)
    graph_path = runtime / "graphs/skill-dependency-graph.json"

    def generate() -> dict[str, Any]:
        result = _run(root, "graph", "--runtime-root", str(runtime))
        assert result.returncode == 0, result.stdout + result.stderr
        return json.loads(graph_path.read_text(encoding="utf-8"))

    def order_edges(graph: dict[str, Any]) -> Counter[tuple[str, str]]:
        return Counter(
            (edge["source_ref"]["id"], edge["target_ref"]["id"])
            for edge in graph["edges"]
            if edge["display_label"] == "order"
        )

    before = generate()
    original_order = [record["ref"]["id"] for record in before["invocation_order"]]
    previous_edges = order_edges(before)
    source, target = next(
        pair for pair in combinations(original_order, 2) if pair not in previous_edges
    )
    dependency_path = root / "agents/skills/skill-dependencies.yaml"
    dependency_map = yaml.safe_load(dependency_path.read_text(encoding="utf-8"))
    before_skill, after_skill = (ref.removeprefix("skill:") for ref in (source, target))
    dependency_map["skill_dependencies"][before_skill]["order_constraints"].append(
        {
            "before": before_skill,
            "after": after_skill,
            "reason": "test order constraint",
        }
    )
    dependency_path.write_text(
        yaml.safe_dump(dependency_map, sort_keys=False), encoding="utf-8"
    )

    graph = generate()
    assert order_edges(graph) == previous_edges + Counter({(source, target): 1})
    invocation_order = [record["ref"]["id"] for record in graph["invocation_order"]]
    assert invocation_order.index(source) < invocation_order.index(target)
