from __future__ import annotations

import json
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_profile_inventory_is_canonical_and_luna_first() -> None:
    topology = json.loads((ROOT / "agents/execution_topology.json").read_text())
    profiles = topology["physical_execution_profiles"]

    assert topology["schema_id"] == "skill_bound_execution_topology_v2"
    assert (
        "effective permissions are inherited from the parent session"
        in topology["authority_owner"]
    )
    registry = tomllib.loads((ROOT / "agents/model_profiles.toml").read_text())
    registered = {p["id"]: p for p in registry["model_profiles"]}
    assert profiles and len({p["id"] for p in profiles}) == len(profiles)
    assert registered[profiles[0]["id"]]["owner"] == "luna"
    assert topology["default_subagent"]["model"] == profiles[0]["model"]
    for profile in profiles:
        source = registered[profile["id"]]
        assert (profile["model"], profile["reasoning_effort"]) == (
            source["model"],
            source["reasoning_effort"],
        )
    assert topology["default_subagent"]["fork_turns"] == "none"
    assert topology["default_subagent"]["effective_runtime_readback"] == "unverified"
    assert topology["default_subagent"]["unavailable_policy"] == "no_profile_fallback"
    assert all("logical_role_id" not in profile for profile in profiles)
    assert all("work_scope_class" in profile for profile in profiles)
    assert all("authority_class" not in profile for profile in profiles)


def test_logical_roles_and_skills_keep_separate_owners() -> None:
    topology = json.loads((ROOT / "agents/execution_topology.json").read_text())

    assert topology["logical_role_owner"] == "agents/agents_config.json"
    assert topology["skill_owner"] == "agents/skills"
    assert topology["profile_binding_owner"].startswith("agents/model_profiles.toml")
    assert topology["communication_skill"] == "direct-luna-communication"
    assert (
        topology["projection_policy"]["new_logical_role_may_add_physical_profile"]
        is False
    )
    assert (ROOT / "agents/skills/direct-luna-communication.md").is_file()
