# @dependency-start
# contract test
# responsibility Keeps schema reference resolution local.
# upstream implementation ../../schemas/agent-canon/tool-catalog.schema.json owns tool catalog shape
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns explicit native validation argv
# @dependency-end
"""Local schema references."""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCHEMA_ROOT = ROOT / "schemas" / "agent-canon"


def test_schema_refs_are_local_only() -> None:
    """Schemas contain no remote reference resolution edges."""
    for path in SCHEMA_ROOT.glob("*.schema.json"):
        schema = json.loads(path.read_text(encoding="utf-8"))
        refs = []

        def collect(value: object) -> None:
            if isinstance(value, dict):
                if isinstance(value.get("$ref"), str):
                    refs.append(value["$ref"])
                for child in value.values():
                    collect(child)
            elif isinstance(value, list):
                for child in value:
                    collect(child)

        collect(schema)
        assert all(ref.startswith("#/") for ref in refs), (path, refs)
