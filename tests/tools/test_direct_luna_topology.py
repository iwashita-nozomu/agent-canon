from __future__ import annotations

import json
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
    assert topology["default_subagent"]["model"] == "gpt-6-luna"
    assert topology["default_subagent"]["fork_turns"] == "none"
    assert topology["default_subagent"]["effective_runtime_readback"] == "unverified"
    assert topology["default_subagent"]["unavailable_policy"] == "no_profile_fallback"
    assert len(profiles) == 6
    assert [profile["id"] for profile in profiles[:3]] == [
        "luna_reasoning_high",
        "luna_implementation_xhigh",
        "luna_ship_xhigh",
    ]
    assert all("logical_role_id" not in profile for profile in profiles)
    assert all("work_scope_class" in profile for profile in profiles)
    assert all("authority_class" not in profile for profile in profiles)
    assert {profile["id"]: profile["model"] for profile in profiles} == {
        "luna_reasoning_high": "gpt-6-luna",
        "luna_implementation_xhigh": "gpt-6-luna",
        "luna_ship_xhigh": "gpt-6-luna",
        "terra_cross_cutting_read_only": "gpt-6-astra",
        "spark_implementation_low": "gpt-6-luna",
        "mini_skill_evaluator_medium": "gpt-6-luna",
    }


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
