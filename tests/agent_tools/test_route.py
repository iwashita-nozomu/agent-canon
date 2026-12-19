"""Tests for the short task routing helper."""

# @dependency-start
# contract test
# responsibility Tests short task routing helper behavior and explicit capability owner partitions.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns the native route selector
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns native capability preflight/decision behavior
# upstream design ../../documents/design/tool-skill-routing-refactor.md defines naming policy
# upstream design ../../.codex/personal/skills/code-visualization/SKILL.md owns the runtime direct-route text
# upstream design ../../agents/skills/code-visualization.md owns visualization selection and native renderer routing
# @dependency-end

from __future__ import annotations

import copy
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import tomllib
import yaml

PROJECT_ROOT = Path(__file__).resolve().parents[2]
AGENT_CANON_CLI = Path(
    os.environ.get(
        "AGENT_CANON_CLI", str(PROJECT_ROOT / "tools" / "bin" / "agent-canon")
    )
)
CAPABILITY_ROUTE_GOLDEN = (
    PROJECT_ROOT / "tests" / "fixtures" / "capability_route" / "python_golden.json"
)
sys.path.insert(0, str(PROJECT_ROOT))


def _route_environment(
    args: tuple[str, ...], *, cwd_is_local_root: bool = False
) -> dict[str, str]:
    """Isolate local-root fixtures from the runtime's installed-source override."""
    environment = os.environ.copy()
    has_local_root = cwd_is_local_root or any(
        arg == "--root" or arg.startswith("--root=") for arg in args
    )
    if has_local_root:
        environment.pop("AGENT_CANON_SOURCE_ROOT", None)
        environment.pop("AGENT_CANON_ROOT", None)
    return environment


class RouteToolTest(unittest.TestCase):
    """Exercise the native route command output and routing aliases."""

    def test_catalog_loading_needs_no_authoring_tools_or_schema_files(self) -> None:
        """The native router reads its two catalog owners without authoring tools."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            inputs = root / "agents" / "skills"
            inputs.mkdir(parents=True)
            for name in ("catalog.yaml", "skill-dependencies.yaml"):
                shutil.copyfile(
                    PROJECT_ROOT / "agents" / "skills" / name, inputs / name
                )
            environment = _route_environment(("--root", str(root)))
            environment["PATH"] = ""
            result = subprocess.run(
                [
                    str(AGENT_CANON_CLI),
                    "route",
                    "--root",
                    str(root),
                    "--prompt",
                    "$task-routing",
                    "--format",
                    "json",
                ],
                cwd=PROJECT_ROOT,
                env=environment,
                check=False,
                capture_output=True,
                text=True,
            )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("task-routing", json.loads(result.stdout)["matched_skills"])

    def run_route(self, *args: str) -> subprocess.CompletedProcess[str]:
        """Run the native route selector with arguments."""
        if not any(arg == "--mode" or arg.startswith("--mode=") for arg in args):
            args = (*args, "--mode", "repo-changing")
        return subprocess.run(
            [str(AGENT_CANON_CLI), "route", *args],
            cwd=PROJECT_ROOT,
            env=_route_environment(args),
            check=False,
            capture_output=True,
            text=True,
        )

    def run_route_from_cwd(
        self,
        cwd: Path,
        *args: str,
    ) -> subprocess.CompletedProcess[str]:
        """Run the native route selector from a given working directory."""
        return subprocess.run(
            [str(AGENT_CANON_CLI), "route", *args],
            cwd=str(cwd),
            env=_route_environment(args, cwd_is_local_root=True),
            check=False,
            capture_output=True,
            text=True,
        )

    def write_canonical_skill_fixture(
        self,
        root: Path,
        skill_ids: tuple[str, ...] = ("task-routing",),
    ) -> None:
        """Write schema-valid selected catalog/dependency records to a fixture root."""
        source_catalog = yaml.safe_load(
            (PROJECT_ROOT / "agents/skills/catalog.yaml").read_text(encoding="utf-8")
        )
        entries = {entry["id"]: entry for entry in source_catalog["skill_families"]}
        source_catalog["skill_families"] = [
            copy.deepcopy(entries[skill]) for skill in skill_ids
        ]
        catalog_path = root / "agents" / "skills" / "catalog.yaml"
        catalog_path.parent.mkdir(parents=True, exist_ok=True)
        catalog_path.write_text(
            yaml.safe_dump(source_catalog, sort_keys=False), encoding="utf-8"
        )
        source_dependencies = yaml.safe_load(
            (PROJECT_ROOT / "agents/skills/skill-dependencies.yaml").read_text(
                encoding="utf-8"
            )
        )
        source_dependencies["skill_dependencies"] = {
            skill: copy.deepcopy(source_dependencies["skill_dependencies"][skill])
            for skill in skill_ids
        }
        dependency_path = root / "agents" / "skills" / "skill-dependencies.yaml"
        dependency_path.write_text(
            yaml.safe_dump(source_dependencies, sort_keys=False), encoding="utf-8"
        )

    def test_area_outputs_short_tool_and_skill(self) -> None:
        """Area routing should keep names short and machine-readable."""
        result = self.run_route(
            "--area", "checks", "--risk", "focused", "--changed", "README.md"
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("ROUTE=task-routing", result.stdout)
        self.assertIn("AREA=checks", result.stdout)
        self.assertIn("TOOL=tools/bin/agent-canon route", result.stdout)
        self.assertIn("SKILL=task-routing", result.stdout)
        self.assertIn(
            "COMMANDS=tools/bin/agent-canon classify-path-risk --paths-file "
            "<changed-paths-file> --format text",
            result.stdout,
        )
        self.assertIn("changed=README.md", result.stdout)

    def test_area_commands_match_list_and_current_native_entries(self) -> None:
        """List and area routes should expose live commands without stale paths."""
        listed = self.run_route("--list", "--format", "json")
        self.assertEqual(listed.returncode, 0, listed.stdout + listed.stderr)
        rows = json.loads(listed.stdout)
        by_key = {row["key"]: row for row in rows}
        for area, row in by_key.items():
            with self.subTest(area=area):
                result = self.run_route("--area", area, "--format", "json")
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertEqual(decision["area"], area)
                self.assertEqual(decision["commands"], row["commands"])

        all_commands = [command for row in rows for command in row["commands"]]
        self.assertIn(
            "tools/bin/agent-canon repo-structure-contract --root <root> --format json",
            by_key["structure"]["commands"],
        )
        self.assertIn(
            "tools/bin/agent-canon classify-path-risk --paths-file "
            "<changed-paths-file> --format text",
            by_key["checks"]["commands"],
        )
        self.assertEqual(
            by_key["skills"]["commands"],
            [
                "tools/bin/agent-canon route --prompt <task> "
                "--mode routing-only --format json"
            ],
        )
        for area in ("surface", "profile", "read", "runtime", "tokens", "agents"):
            with self.subTest(decision_area=area):
                self.assertEqual(by_key[area]["commands"], [])
        for area, row in by_key.items():
            with self.subTest(no_area_self_loop=area):
                self.assertNotIn(
                    f"tools/bin/agent-canon route --area {area}", row["commands"]
                )
        self.assertIn(
            "gh pr view <pr-number-or-branch> --repo <owner>/<repo>",
            by_key["remote"]["commands"],
        )
        self.assertIn(
            "gh issue view <issue-number> --repo <owner>/<repo>",
            by_key["remote"]["commands"],
        )
        self.assertIn(
            "gh pr view <pr-number-or-branch> --repo <owner>/<repo>",
            by_key["canon"]["commands"],
        )
        self.assertFalse(
            any(
                "docker/Dockerfile" in command or "test/testrunner.sh" in command
                for command in by_key["env"]["commands"]
            )
        )
        self.assertNotIn("make check-matrix", all_commands)
        self.assertFalse(
            any("repo_structure_contract.py" in command for command in all_commands)
        )
        self.assertFalse(
            any("gh issue view 841" in command for command in all_commands)
        )
        self.assertFalse(
            any("iwashita-nozomu/agent-canon" in command for command in all_commands)
        )

        for command in ("repo-structure-contract", "classify-path-risk"):
            with self.subTest(native_command=command):
                help_result = subprocess.run(
                    [str(AGENT_CANON_CLI), command, "--help"],
                    cwd=PROJECT_ROOT,
                    check=False,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(
                    help_result.returncode,
                    0,
                    help_result.stdout + help_result.stderr,
                )

    def test_route_usage_names_native_cli_entrypoint(self) -> None:
        """Route parse errors should identify the native CLI command."""
        result = self.run_route("--invalid-route-option")

        self.assertEqual(result.returncode, 2)
        self.assertIn("usage: agent-canon route", result.stderr)
        self.assertIn("agent-canon route: error:", result.stderr)
        self.assertNotIn("route.py", result.stderr)

    def test_route_resolves_standalone_source_root(self) -> None:
        """Prompt mode resolves standalone AgentCanon sources from parent and child dirs."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            (root / ".git").touch()
            self.write_canonical_skill_fixture(root, ())
            child = root / "workspace" / "subdir"
            child.mkdir(parents=True, exist_ok=True)
            standalone_child = root / "agents" / "standalone" / "child"
            standalone_child.mkdir(parents=True, exist_ok=True)

            for root_candidate in (root, child):
                result = self.run_route(
                    "--root",
                    str(root_candidate),
                    "--prompt",
                    "小さなルーティング改善を提案してください",
                )

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_route_resolves_standalone_from_cwd(self) -> None:
        """Prompt mode resolves from parent root, any child dir, and standalone child dirs."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            (root / ".git").touch()
            self.write_canonical_skill_fixture(root, ())
            parent_child = root / "workspace" / "subdir"
            parent_child.mkdir(parents=True, exist_ok=True)
            standalone_child = root / "agents" / "standalone" / "child"
            standalone_child.mkdir(parents=True, exist_ok=True)

            for cwd in (root, parent_child, standalone_child):
                result = self.run_route_from_cwd(
                    cwd,
                    "--prompt",
                    "小さなルーティング改善を提案してください",
                )

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_route_rejects_missing_source_root(self) -> None:
        """A root without any AgentCanon catalog emits typed source-root failure."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            result = self.run_route(
                "--root",
                tmp_dir,
                "--prompt",
                "小さなルーティング改善を提案してください",
            )

            self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
            self.assertIn(
                "ROUTE_SOURCE_ROOT_FAILURE=agent_canon_source_root_missing",
                result.stderr,
            )

    def test_long_proposed_tool_name_resolves_to_short_area(self) -> None:
        """Long candidate-list tool names should become aliases."""
        result = self.run_route("--name", "profile_surface_resolver.py")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("STATUS=alias", result.stdout)
        self.assertIn("CANONICAL_AREA=surface", result.stdout)
        self.assertIn(
            "CANONICAL_TOOL=tools/bin/agent-canon route --area surface", result.stdout
        )
        self.assertIn("CANONICAL_SKILL=task-routing", result.stdout)

    def test_long_proposed_skill_name_resolves_to_task_routing(self) -> None:
        """Long candidate-list skill names should become aliases."""
        result = self.run_route("--name", "$runtime-capability-routing")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("CANONICAL_AREA=runtime", result.stdout)
        self.assertIn("CANONICAL_SKILL=task-routing", result.stdout)

    def test_name_lookup_and_prompt_selection_keep_distinct_semantics(self) -> None:
        """Name lookup identifies a Skill while prompt routing selects it."""
        name_result = self.run_route("--name", "change-review", "--format", "text")

        self.assertEqual(
            name_result.returncode, 0, name_result.stdout + name_result.stderr
        )
        self.assertIn("STATUS=canonical", name_result.stdout)
        self.assertIn("CANONICAL_AREA=skills", name_result.stdout)
        self.assertIn("CANONICAL_SKILL=change-review", name_result.stdout)
        self.assertNotIn("SKILLS=", name_result.stdout)

        prompt_result = self.run_route(
            "--prompt", "$change-review", "--mode", "routing-only", "--format", "json"
        )

        self.assertEqual(
            prompt_result.returncode, 0, prompt_result.stdout + prompt_result.stderr
        )
        decision = json.loads(prompt_result.stdout)
        self.assertEqual(decision["mode"], "routing-only")
        self.assertIn("change-review", decision["matched_skills"])

    def test_search_area_exposes_native_text_and_explicit_semantic_routes(self) -> None:
        """Search routing should select text or semantic owners explicitly."""
        result = self.run_route("--area", "search", "--risk", "focused")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("AREA=search", result.stdout)
        self.assertIn("NEXT_ACTION=select_search_provider", result.stdout)
        self.assertIn("--providers text --regex", result.stdout)
        self.assertIn("--providers semantic", result.stdout)
        self.assertNotIn("--refresh-index", result.stdout)

    def test_search_alias_resolves_to_search_area(self) -> None:
        """Legacy vector-search names should route to the retained search entrypoint."""
        result = self.run_route("--name", "vector_search.py")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("CANONICAL_AREA=search", result.stdout)
        self.assertIn(
            "CANONICAL_TOOL=tools/bin/agent-canon route --area search", result.stdout
        )

    def test_private_subagent_startup_aliases_are_unknown_names(self) -> None:
        """Historical startup labels should not resolve as route aliases."""
        for alias in (
            "subagent-beginning",
            "_subagent-beginning",
            "subagent-startup",
            "_subagent-startup",
        ):
            with self.subTest(alias=alias):
                result = self.run_route("--name", alias, "--format", "text")

                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn("STATUS=unknown", result.stdout)
                self.assertIn("CANONICAL_AREA=", result.stdout)

    def test_unknown_legacy_search_alias_fails(self) -> None:
        """Unknown legacy-like search names must not silently resolve."""
        result = self.run_route("--name", "search_legacy.py")

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("STATUS=unknown", result.stdout)
        self.assertIn("CANONICAL_AREA=", result.stdout)

    def test_prompt_routes_repo_changing_skill_set(self) -> None:
        """Prompt routing should expose concrete public skills, not only area aliases."""
        result = self.run_route(
            "--prompt",
            (
                "$agent-orchestration $task-routing $result-artifact-writeout "
                "スキル選択ルーティングも含めて修正してください。"
                "マルチエージェントでログのレポートを残す。"
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["route"], "skill-selection")
        self.assertEqual(decision["mode"], "repo-changing")
        self.assertEqual(decision["skills"][0], "agent-orchestration")
        self.assertIn("codex-task-workflow", decision["skills"])
        self.assertIn("agent-orchestration", decision["active_skills"])
        self.assertIn("task-routing", decision["active_skills"])
        self.assertNotIn("subagent-bootstrap", decision["active_skills"])
        self.assertIn("agent-orchestration", decision["matched_skills"])
        self.assertIn("result-artifact-writeout", decision["matched_skills"])

    def test_math_correction_routes_math_owner_before_infrastructure_symptom(
        self,
    ) -> None:
        """A mathematical correction keeps a JIT-looking symptom in the math route."""
        result = self.run_route(
            "--prompt",
            "$computational-optimization 修正して。solver の residual が収束しない。"
            "更新式と停止条件を確認し、JIT は変更しない。",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("computational-optimization", decision["active_skills"])
        self.assertNotIn("subagent-bootstrap", decision["active_skills"])
        self.assertNotIn("environment-maintenance", decision["active_skills"])

    def test_explicit_math_owner_survives_proof_tool_context(self) -> None:
        """An explicit computational owner remains authoritative without keywords."""
        result = self.run_route(
            "--prompt",
            "$computational-optimization $algorithm-proof-exploration IR repair",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("computational-optimization", decision["matched_skills"])

    def test_infrastructure_only_request_is_exempt_from_math_route(self) -> None:
        """An infrastructure-only repair does not acquire mathematical routing."""
        result = self.run_route(
            "--prompt",
            "修正して。Docker build の cache 設定を更新し、コンテナ起動を直す。",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("computational-optimization", decision["matched_skills"])

    def test_residual_log_cleanup_is_not_mathematical_intent(self) -> None:
        """A residual log/CI cleanup has no numerical correction evidence."""
        result = self.run_route(
            "--prompt",
            "CI の residual ログを整理して cleanup する。",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("computational-optimization", decision["matched_skills"])

    def test_solver_residual_convergence_remains_mathematical_intent(self) -> None:
        """Solver residual plus convergence still selects numerical ownership."""
        result = self.run_route(
            "--prompt",
            "$computational-optimization solver の residual convergence を修正する。",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("computational-optimization", decision["matched_skills"])

    def test_research_tasks_put_math_route_before_generic_specialists(self) -> None:
        """T4/T5 expose a conditional math route before generic specialists."""
        alignment = subprocess.run(
            [
                str(AGENT_CANON_CLI),
                "check-agent-runtime-alignment",
                "--root",
                str(PROJECT_ROOT),
            ],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(alignment.returncode, 0, alignment.stdout + alignment.stderr)
        catalog = yaml.safe_load(
            (PROJECT_ROOT / "agents/task_catalog.yaml").read_text(encoding="utf-8")
        )
        route = catalog["math_intent_routes"]["mathematical_correction"]
        self.assertEqual(
            route,
            {
                "id": "mathematical_correction",
                "requires_math_intent": True,
                "activation": "mathematical_or_numerical_correction_evidence",
                "owner_skill": "computational-optimization",
                "reviewer": "mathematical_correctness_reviewer",
            },
        )
        research_family = next(
            family
            for family in catalog["workflow_families"]
            if family["id"] == "research_driven_change"
        )
        self.assertIn(
            "mathematical_correctness_reviewer",
            research_family["roles"]["specialists"],
        )
        for task_id in ("T4", "T5"):
            with self.subTest(task_id=task_id):
                task = next(item for item in catalog["tasks"] if item["id"] == task_id)
                self.assertEqual(task["math_intent_route"], "mathematical_correction")
                self.assertNotIn(
                    "mathematical_correctness_reviewer", task["specialists"]
                )

    def test_math_scope_contract_is_owned_and_routed(self) -> None:
        """The math role and orchestration retain the mathematical owner route."""
        orchestration = (
            PROJECT_ROOT / "agents" / "skills" / "agent-orchestration.md"
        ).read_text(encoding="utf-8")
        self.assertIn(
            "[computational-optimization](computational-optimization.md)",
            orchestration,
        )

        team_config = json.loads(
            (PROJECT_ROOT / "agents" / "agents_config.json").read_text(encoding="utf-8")
        )
        math_role = next(
            role
            for role in team_config["specialist_roles"]
            if role["id"] == "mathematical_correctness_reviewer"
        )
        self.assertEqual(math_role["codex_agents"], ["reviewer"])
        self.assertEqual(math_role["write_policy"]["mode"], "artifacts_only")
        reviewer_view = tomllib.loads(
            (PROJECT_ROOT / ".codex" / "agents" / "reviewer.toml").read_text(
                encoding="utf-8"
            )
        )
        registry = tomllib.loads(
            (PROJECT_ROOT / "agents/model_profiles.toml").read_text()
        )
        binding = registry["role_profile_bindings"]["reviewer"]
        expected = next(
            profile
            for profile in registry["model_profiles"]
            if profile["id"] == binding
        )
        self.assertEqual(reviewer_view["model"], expected["model"])
        self.assertEqual(
            reviewer_view["model_reasoning_effort"], expected["reasoning_effort"]
        )

    def test_prompt_routes_direct_review_to_change_review_without_bootstrap(
        self,
    ) -> None:
        """Direct review prompts should activate change-review, not implementation handoff."""
        for prompt in (
            "$change-review レビューしてください",
            "$change-review 変更レビューして",
        ):
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertIn("change-review", decision["matched_skills"])
                self.assertIn("change-review", decision["active_skills"])
                self.assertNotIn("subagent-bootstrap", decision["active_skills"])

    def test_prompt_routes_related_skill_candidates_without_activating(self) -> None:
        """Related skill metadata should guide later waves without expanding active skills."""
        result = self.run_route(
            "--prompt",
            "$task-routing スキルが重いので分割し、関連スキルを明示して実行時に適切なスキルを使う",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("task-routing", decision["active_skills"])
        self.assertNotIn("bounded-owner-route", decision["related_skill_candidates"])
        self.assertNotIn("bounded-owner-route", decision["active_skills"])
        self.assertIn("task-routing", decision["related_skills"])
        self.assertNotIn(
            "bounded-owner-route", decision["related_skills"].get("task-routing", ())
        )

    def test_prompt_preserves_test_design_related_skills_for_validation_failure(
        self,
    ) -> None:
        """Validation prose alone must not select an implementation or test owner."""
        result = self.run_route(
            "--prompt",
            "failed validation; do not delete tests or weaken oracle before repair",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("codex-task-workflow", decision["matched_skills"])
        self.assertNotIn("test-design", decision["matched_skills"])

    def test_prompt_preserves_explicit_test_design_related_skills(self) -> None:
        """Explicit $test-design routing should keep its catalog metadata."""
        result = self.run_route(
            "--prompt",
            "$test-design で validation failure を診断して",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("test-design", decision["matched_skills"])
        self.assertIn("oop-readability-check", decision["related_skill_candidates"])
        self.assertIn("change-review", decision["related_skill_candidates"])

    def test_prompt_routes_user_guided_debugging_cadence(self) -> None:
        """PR 359 cadence prompts should select user-guided-debugging."""
        prompts = (
            "$user-guided-debugging Use user-guided refactor cadence: show one concrete issue, patch only that target, and do not run validation unless I ask.",
            "$user-guided-debugging Use user-guided debugging: one issue at a time with visible problem statements before each edit.",
            "$user-guided-debugging ユーザー主導リファクタで、問題点を出してから1件ずつ修正して。",
            "$user-guided-debugging Debug 1 issue 1 fix; no validation unless asked after the patch.",
        )
        for prompt in prompts:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertIn("user-guided-debugging", decision["matched_skills"])
                self.assertIn("user-guided-debugging", decision["active_skills"])
                self.assertNotIn("refactor-loop", decision["matched_skills"])
                self.assertNotIn("refactor-loop", decision["active_skills"])

    def test_prompt_routes_explicit_grilling_interview(self) -> None:
        """Explicit grilling requests activate the read-only interview skill."""
        for prompt in (
            "$grilling grill me on this deployment plan",
            "$grilling: stress-test this decision before implementation",
        ):
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertIn("grilling", decision["matched_skills"])
                self.assertIn("grilling", decision["active_skills"])
                self.assertNotIn(
                    "agent-orchestration", decision["related_skill_candidates"]
                )

    def test_prompt_does_not_route_grilling_for_ordinary_implementation(self) -> None:
        """Ordinary implementation language remains outside the grilling route."""
        result = self.run_route(
            "--prompt",
            "Implement the deployment plan and run the focused smoke test.",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("grilling", decision["matched_skills"])
        self.assertNotIn("grilling", decision["active_skills"])

    def test_repository_topic_clone_routes_repository_kind_as_decorator(self) -> None:
        """Parent, dependency, and standalone clones share one generic owner."""
        scenarios = (
            (
                "$repository-topic-clone Clone a parent repository topic branch into workspace/<topic>/<repo>.",
                False,
            ),
            (
                "$repository-topic-clone $dependency-module-change Clone a dependency source topic branch and then update its gitlink.",
                True,
            ),
            (
                "$repository-topic-clone Clone a standalone repository into a workspace topic branch.",
                False,
            ),
            (
                "$repository-topic-clone Clone the repository topic, then make a small .gitignore change whose broader owner also requires workflow docs.",
                False,
            ),
        )
        for prompt, dependency_expected in scenarios:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertIn("repository-topic-clone", decision["active_skills"])
                self.assertEqual(
                    "dependency-module-change" in decision["matched_skills"],
                    dependency_expected,
                )
                if ".gitignore" in prompt:
                    self.assertNotIn("bounded-owner-route", decision["matched_skills"])

    def test_prompt_routes_patch_only_no_validation_as_implementation(self) -> None:
        """No-validation clauses after patch-only work should not mean no patch."""
        result = self.run_route(
            "--prompt",
            (
                "$user-guided-debugging Use user-guided refactor cadence: show one concrete issue, "
                "patch only that target, and do not run validation unless I ask."
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["mode"], "repo-changing")
        self.assertNotIn("subagent-bootstrap", decision["active_skills"])
        self.assertNotIn("subagent-bootstrap", decision["skills"])

    def test_prompt_plain_refactor_does_not_route_user_guided_debugging(self) -> None:
        """Ordinary refactor prompts should not select user-guided-debugging."""
        result = self.run_route(
            "--prompt",
            "$structure-refactor Refactor the repository routing helpers.",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("user-guided-debugging", decision["matched_skills"])
        self.assertNotIn("user-guided-debugging", decision["active_skills"])
        self.assertIn("structure-refactor", decision["matched_skills"])
        self.assertIn("structure-refactor", decision["active_skills"])

    def test_prompt_docs_update_no_validation_preference_does_not_route_user_guided_debugging(
        self,
    ) -> None:
        """Ordinary validation preferences should not select user-guided cadence."""
        result = self.run_route(
            "--prompt",
            "Please update the docs; no validation unless asked.",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("user-guided-debugging", decision["matched_skills"])
        self.assertNotIn("user-guided-debugging", decision["active_skills"])

    def test_prompt_path_only_agent_canon_review_does_not_route_update(self) -> None:
        """Path-only read-only review prompts should not select AgentCanon update."""
        result = self.run_route(
            "--prompt",
            "Review vendor/agent-canon for routing issues. Do not edit files.",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("agent-canon-update", decision["matched_skills"])
        self.assertNotIn("agent-canon-update", decision["active_skills"])

    def test_prompt_routes_agent_canon_update_intent(self) -> None:
        """Retired vendor/pin prompts must not revive the old update lane."""
        prompts = (
            "Update vendor/agent-canon submodule pin.",
            "Sync vendor/agent-canon and repair the root runtime view.",
            "Use the standalone AgentCanon topic branch and fix the source PR.",
        )
        for prompt in prompts:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertNotIn("agent-canon-update", decision["matched_skills"])

    def test_prompt_routes_repo_owned_tool_routing_feedback(self) -> None:
        """Repo-owned tool routing feedback should activate task-routing."""
        result = self.run_route(
            "--prompt",
            (
                "$task-routing レポ内の自作ツールへの自動ルーティングが全くされません。"
                "ツールを逐次呼ぶこととスキルの動的ルーティングも直して。"
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("task-routing", decision["active_skills"])
        self.assertIn("tool-finding-report", decision["related_skill_candidates"])
        self.assertIn("agent-log-analysis", decision["related_skill_candidates"])

    def test_code_visualization_owner_documents_native_renderer_input(self) -> None:
        """The canonical owner exposes its native renderer route."""
        canonical_text = (
            PROJECT_ROOT / "agents" / "skills" / "code-visualization.md"
        ).read_text(encoding="utf-8")
        direct_start = canonical_text.index("## Source Evidence Routes")
        direct_text = canonical_text[direct_start:]
        self.assertIn("render-dependency-manifest-graph", direct_text)
        self.assertIn("`--graph-tsv`", direct_text)
        self.assertIn("existing checker TSV", direct_text)
        self.assertIn("default checker input", direct_text)
        self.assertIn("`--fail-on-broken`", direct_text)

    def test_prompt_routes_code_visualization_for_native_graph_input(
        self,
    ) -> None:
        """A native dependency graph rendering request selects its owning skill."""
        result = self.run_route(
            "--prompt",
            (
                "$code-visualization render the existing dependency graph "
                "from native TSV input"
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("code-visualization", decision["matched_skills"])
        self.assertIn("code-visualization", decision["active_skills"])

    def test_prompt_file_routes_through_python_owner(self) -> None:
        """Prompt files should use the Python routing owner."""
        prompt = "$task-routing スキルとツールのルーティングが遅すぎるので改善して"
        with tempfile.TemporaryDirectory() as tmp_dir:
            prompt_path = Path(tmp_dir) / "prompt.txt"
            prompt_path.write_text(prompt, encoding="utf-8")
            python_result = self.run_route(
                "--prompt-file",
                str(prompt_path),
                "--format",
                "json",
            )

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertEqual(python_decision["schema"], "agent_canon.route.skill_route.v1")
        self.assertIn("task-routing", python_decision["active_skills"])
        for key in ("skills", "active_skills", "deferred_skills", "matched_skills"):
            self.assertIn(key, python_decision)

    def test_prompt_routes_old_tool_document_cleanup(self) -> None:
        """Old tool and document cleanup requests should enter document-canon cleanup."""
        result = self.run_route(
            "--prompt",
            "$document-canon-cleanup 古いツール，文書の掃除を",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("document-canon-cleanup", decision["matched_skills"])
        self.assertIn("document-canon-cleanup", decision["active_skills"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_routes_gpu_execution(self) -> None:
        """GPU execution prompts should activate the managed GPU execution skill."""
        result = self.run_route(
            "--prompt",
            "$gpu-execution Python実行はExperimentRunnerに移譲し，GPU利用では先取無効を追加して実行",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("gpu-execution", decision["matched_skills"])
        self.assertIn("gpu-execution", decision["active_skills"])
        self.assertIn("experiment-lifecycle", decision["related_skill_candidates"])
        self.assertIn(
            "computational-optimization", decision["related_skill_candidates"]
        )

    def test_prompt_routes_codex_report_document_repo_optimization(self) -> None:
        """Codex report and document based repo optimization should not fall through."""
        result = self.run_route(
            "--prompt",
            "$agent-log-analysis $document-canon-cleanup $structure-refactor "
            "Codexのレポとか文書とか見ながら，ここのレポの最適化を行ってください",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        for skill in (
            "agent-log-analysis",
            "document-canon-cleanup",
            "structure-refactor",
        ):
            self.assertIn(skill, decision["matched_skills"])
            self.assertIn(skill, decision["active_skills"])
        self.assertIn("report-writing", decision["related_skill_candidates"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_routes_explicit_reader_report_to_report_writing(self) -> None:
        """Explicit reader-facing report requests should activate report-writing."""
        result = self.run_route(
            "--prompt",
            "$report-writing $structure-planning $result-artifact-writeout "
            "評価レポートを作り，source packet と limitations を含めて",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("report-writing", decision["matched_skills"])
        self.assertIn("report-writing", decision["active_skills"])
        self.assertIn("structure-planning", decision["skills"])

    def test_prompt_router_rejects_private_skill_in_public_catalog(self) -> None:
        """Underscore-prefixed skills are private and stay out of public routing."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_canonical_skill_fixture(root)
            catalog = root / "agents/skills/catalog.yaml"
            data = yaml.safe_load(catalog.read_text(encoding="utf-8"))
            entry = data["skill_families"][0]
            entry["id"] = "_private-skill"
            entry["canonical_doc"] = "agents/skills/_private-skill.md"
            entry["shim"] = ".codex/personal/skills/_private-skill/SKILL.md"
            entry["discovery"]["name"] = "_private-skill"
            catalog.write_text(yaml.safe_dump(data, sort_keys=False), encoding="utf-8")
            dependencies = root / "agents/skills/skill-dependencies.yaml"
            dependency_data = yaml.safe_load(dependencies.read_text(encoding="utf-8"))
            dependency_data["skill_dependencies"]["_private-skill"] = dependency_data[
                "skill_dependencies"
            ].pop("task-routing")
            dependencies.write_text(
                yaml.safe_dump(dependency_data, sort_keys=False), encoding="utf-8"
            )

            result = self.run_route(
                "--root",
                str(root),
                "--prompt",
                "private skill",
                "--format",
                "json",
            )

            self.assertEqual(result.returncode, 2)
            self.assertIn("must be public", result.stderr)

    def test_prompt_routes_skill_visibility_naming_to_task_routing(self) -> None:
        """Skill visibility naming requests belong to the routing skill surface."""
        prompt = "$task-routing UserFacingなスキルとそうでないものを命名で分ける。private skill は _ 始まりにする"
        result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("task-routing", decision["active_skills"])

    def test_prompt_private_startup_aliases_do_not_activate_public_skills(
        self,
    ) -> None:
        """Private startup route labels should not become public prompt skills."""
        private_aliases = (
            "subagent-beginning",
            "_subagent-beginning",
            "subagent-startup",
            "_subagent-startup",
        )
        result = self.run_route(
            "--prompt",
            " ".join(private_aliases),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        for field in ("skills", "active_skills", "matched_skills"):
            for alias in private_aliases:
                self.assertNotIn(alias, decision[field])
            self.assertNotIn("subagent-bootstrap", decision[field])

    def test_prompt_structural_startup_fields_do_not_activate_subagent_bootstrap(
        self,
    ) -> None:
        """Generated structural route fields should stay out of public skill routing."""
        result = self.run_route(
            "--prompt",
            "\n".join(
                [
                    "subagent_startup_route: agents/internal-routines/subagent-startup.md",
                    "internal_skill_routes: agents/internal-routines/subagent-startup.md",
                ]
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("subagent-bootstrap", decision["matched_skills"])
        self.assertNotIn("subagent-bootstrap", decision["active_skills"])

    def test_prompt_routes_official_skill_delegation_to_task_routing(self) -> None:
        """Official skill delegation prompts should enter the deterministic router."""
        prompt = "$task-routing 公式スキルで賄えるところを移譲して"
        python_result = self.run_route(
            "--prompt",
            prompt,
            "--mode",
            "routing-only",
            "--format",
            "json",
        )

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertEqual(python_decision["mode"], "routing-only")
        self.assertIn("task-routing", python_decision["matched_skills"])
        self.assertIn("task-routing", python_decision["active_skills"])
        self.assertNotEqual(
            python_decision["evidence"], "mode=routing-only;matched=none"
        )

    def test_prompt_routes_agent_learning_and_oop_readability(self) -> None:
        """Weak historical skill surfaces should be recommended from contextual prompts."""
        result = self.run_route(
            "--prompt",
            "$agent-learning $oop-readability-check こういう止まり方の再発防止と OOP readability check を見直す",
            "--mode",
            "routing-only",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["mode"], "routing-only")
        self.assertIn("agent-learning", decision["skills"])
        self.assertIn("oop-readability-check", decision["skills"])

    def test_prompt_routes_skill_tool_call_coverage_to_log_analysis(self) -> None:
        """Toolcall and Skillcall coverage requests should route to runtime log analysis."""
        prompts = (
            "$agent-log-analysis ToolCall と SkillCall が50%くらいなのでルーティング coverage を調査して実装して",
            "$agent-log-analysis ログを確認して，スキル修正",
        )

        for prompt in prompts:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertIn("agent-log-analysis", decision["skills"])
                self.assertIn("agent-log-analysis", decision["matched_skills"])
                self.assertIn("agent-log-analysis", decision["active_skills"])

    def test_prompt_routes_current_dashboard_skillization_request(self) -> None:
        """Dashboard-driven skillization should route analysis, routing, and repair follow-up."""
        result = self.run_route(
            "--prompt",
            "$agent-log-analysis $task-routing $runtime-log-repair ログをすべて解析して，頻発する作業をスキルにしてルーティングを改善",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("agent-log-analysis", decision["matched_skills"])
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("runtime-log-repair", decision["matched_skills"])
        self.assertIn("agent-log-analysis", decision["active_skills"])
        self.assertIn("task-routing", decision["active_skills"])
        self.assertIn("runtime-log-repair", decision["active_skills"])

    def test_prompt_routes_skill_miss_cause_repair_to_runtime_log_repair(self) -> None:
        """Skill-miss cause repair should not leave runtime-log-repair related-only."""
        result = self.run_route(
            "--prompt",
            "$runtime-log-repair $agent-log-analysis $task-routing ログをすべて解析して，頻発する作業をスキルにしてルーティングを改善して下さい.スキルミスも原因を特定して修正",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("runtime-log-repair", decision["matched_skills"])
        self.assertIn("runtime-log-repair", decision["active_skills"])

    def test_prompt_routes_codex_loading_priority_document_sweep(self) -> None:
        """Codex loading-priority document sweeps should route structure and document canon."""
        result = self.run_route(
            "--prompt",
            "$structure-refactor $document-canon-cleanup レポのルールを丁寧に見て，Codexの読み込みプライオリティを考えて上位文書から怪文書に至るまで漏らさず修正",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("structure-refactor", decision["matched_skills"])
        self.assertIn("document-canon-cleanup", decision["matched_skills"])
        self.assertIn("structure-refactor", decision["active_skills"])
        self.assertIn("document-canon-cleanup", decision["active_skills"])
        self.assertNotIn("agent-log-analysis", decision["matched_skills"])

    def test_prompt_routes_algorithm_test_first_feedback(self) -> None:
        """Proof-oriented algorithm feedback stays with proof owners, not math inference."""
        result = self.run_route(
            "--prompt",
            "$algorithm-proof-exploration $agent-learning アルゴリズム修正時にテストから直し始めるのをやめてください",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        for skill in (
            "algorithm-proof-exploration",
            "agent-learning",
        ):
            self.assertIn(skill, decision["matched_skills"])
        self.assertIn("algorithm-proof-exploration", decision["active_skills"])
        self.assertNotIn("computational-optimization", decision["matched_skills"])
        self.assertNotIn("test-design", decision["matched_skills"])
        self.assertNotIn("test-design", decision["active_skills"])
        self.assertIn("agent-learning", decision["active_skills"])

    def test_prompt_routes_runtime_dashboard_repair_to_runtime_log_repair(self) -> None:
        """Runtime dashboard repair prompts should activate runtime-log-repair."""
        result = self.run_route(
            "--prompt",
            (
                "$runtime-log-repair runtime dashboard next actions: repair failing hook evidence and "
                "AGENT_RUNTIME_DASHBOARD_HOOK_WORKFLOW_MISSING"
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("runtime-log-repair", decision["matched_skills"])
        self.assertIn("runtime-log-repair", decision["active_skills"])

    def test_name_resolution_resolves_public_skill_ids(self) -> None:
        """Public skill ids should resolve through the skill catalog."""
        result = self.run_route("--name", "runtime-log-repair")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("NAME=runtime-log-repair", result.stdout)
        self.assertIn("STATUS=canonical", result.stdout)
        self.assertIn("CANONICAL_AREA=skills", result.stdout)
        self.assertIn("CANONICAL_SKILL=runtime-log-repair", result.stdout)

    def test_dependency_placement_change_routes_design_before_maintenance(
        self,
    ) -> None:
        """An explicit dependency-placement change selects its design owner first."""
        result = self.run_route(
            "--prompt",
            "$dependency-design $environment-maintenance dependency placement change",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("dependency-design", decision["skills"])
        self.assertIn("environment-maintenance", decision["skills"])
        self.assertLess(
            decision["skills"].index("dependency-design"),
            decision["skills"].index("environment-maintenance"),
        )
        self.assertLess(
            decision["active_skills"].index("dependency-design"),
            decision["active_skills"].index("environment-maintenance"),
        )

    def test_environment_inspection_keeps_dependency_design_candidate_only(
        self,
    ) -> None:
        """Inspecting installed packages does not select dependency layout design."""
        result = self.run_route(
            "--prompt",
            "$environment-maintenance inspect installed packages",
            "--mode",
            "routing-only",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("environment-maintenance", decision["active_skills"])
        self.assertNotIn("dependency-design", decision["active_skills"])
        self.assertIn("dependency-design", decision["related_skill_candidates"])

    def test_devcontainer_exec_routes_existing_container_only(self) -> None:
        """Existing-container exec prompts must avoid maintenance routes."""
        result = self.run_route(
            "--prompt",
            "$devcontainer-exec devcontainer exec --workspace-folder . zsh これで行けるっしょ？",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("devcontainer-exec", decision["matched_skills"])
        self.assertIn("devcontainer-exec", decision["active_skills"])
        self.assertNotIn("environment-maintenance", decision["matched_skills"])
        self.assertNotIn("environment-maintenance", decision["active_skills"])
        self.assertNotIn("dependency-design", decision["matched_skills"])
        self.assertNotIn("dependency-design", decision["active_skills"])

    def test_devcontainer_maintenance_terms_still_route_maintenance(self) -> None:
        """Devcontainer configuration/build prompts retain maintenance routing."""
        result = self.run_route(
            "--prompt",
            "$environment-maintenance devcontainer configuration build update",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("environment-maintenance", decision["matched_skills"])
        self.assertIn("environment-maintenance", decision["active_skills"])
        self.assertNotIn("devcontainer-exec", decision["matched_skills"])

    def test_japanese_existing_container_test_prompt_routes_exec(self) -> None:
        """Generic container-test wording must not invent a Dev Container route."""
        result = self.run_route(
            "--prompt",
            "コンテナ内に一時的に入ってテストすれば？",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("devcontainer-exec", decision["matched_skills"])
        self.assertNotIn("devcontainer-exec", decision["active_skills"])
        self.assertNotIn("environment-maintenance", decision["matched_skills"])

    def test_prompt_does_not_route_ordinary_url_or_report_text_to_runtime_log_repair(
        self,
    ) -> None:
        """Ordinary source URL and report wording should not trigger runtime-log repair."""
        prompts = (
            "consulted source URLs are missing from the literature survey notes",
            "Reference missing URLs in the README link list",
            "workflow attribution section in this report",
        )

        for prompt in prompts:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertNotIn("runtime-log-repair", decision["matched_skills"])
                self.assertNotIn("runtime-log-repair", decision["active_skills"])
                self.assertNotIn("runtime-log-repair", decision["skills"])
                self.assertNotIn(
                    "runtime-log-repair",
                    decision["related_skill_candidates"],
                )

    def test_prompt_routes_pr_cleanup_to_pr_processing(self) -> None:
        """PR cleanup prompts should activate pr-processing."""
        result = self.run_route(
            "--prompt",
            "$pr-processing PRを片付けてください。LocalもMainに追従",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("pr-processing", decision["matched_skills"])
        self.assertIn("pr-processing", decision["active_skills"])

    def test_prompt_routes_docs_check_failure_to_md_style_check(self) -> None:
        """Docs check failures should activate md-style-check."""
        result = self.run_route(
            "--prompt",
            "$md-style-check docs check が失敗しているので直して",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("md-style-check", decision["matched_skills"])
        self.assertIn("md-style-check", decision["active_skills"])

    def test_prompt_routes_experiment_run_results_to_lifecycle(self) -> None:
        """Experiment run/result prompts should activate lifecycle and suggest writeout."""
        result = self.run_route(
            "--prompt",
            "$experiment-lifecycle experiment run artifacts を保存して実験結果をまとめて",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("experiment-lifecycle", decision["matched_skills"])
        self.assertIn("experiment-lifecycle", decision["active_skills"])
        self.assertNotIn("result-artifact-writeout", decision["skills"])
        self.assertIn("result-artifact-writeout", decision["related_skill_candidates"])

    def test_prompt_routes_result_save_export_to_writeout(self) -> None:
        """Result save/export prompts should activate result-artifact-writeout."""
        result = self.run_route(
            "--prompt",
            "$result-artifact-writeout save result and export result as a durable artifact with raw summary",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("result-artifact-writeout", decision["matched_skills"])
        self.assertIn("result-artifact-writeout", decision["active_skills"])

    def test_prompt_routes_missed_skill_invocation_feedback(self) -> None:
        """Missed skill feedback should reach routing, log analysis, and learning surfaces."""
        result = self.run_route(
            "--prompt",
            "$task-routing $agent-log-analysis $agent-learning 適切にスキルが呼ばれないです．関連スキルの記述を絞りすぎ",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        for skill in ("task-routing", "agent-log-analysis", "agent-learning"):
            self.assertIn(skill, decision["matched_skills"])
            self.assertIn(skill, decision["skills"])
        self.assertIn("task-routing", decision["active_skills"])
        self.assertIn("agent-log-analysis", decision["active_skills"])
        self.assertIn("agent-learning", decision["active_skills"])
        self.assertIn("issue-finding-report", decision["related_skill_candidates"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_routes_source_file_order_feedback(self) -> None:
        """Source file order feedback should reach bounded and Python review routes."""
        result = self.run_route(
            "--prompt",
            "$python-review コードファイル内の順序がわかりにくいです",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("bounded-owner-route", decision["matched_skills"])
        self.assertNotIn("bounded-owner-route", decision["active_skills"])
        self.assertIn("python-review", decision["matched_skills"])
        self.assertIn("python-review", decision["active_skills"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_routes_adaptive_improvement_loop_from_iterative_work(self) -> None:
        """Iterative execution and tuning prompts should activate adaptive loop routing."""
        prompts = (
            "$adaptive-improvement-loop 反復実行系のスキルがうまく作動してない。原因を探して",
            (
                "$adaptive-improvement-loop experiments research tuning iterative code improvement "
                "managed as one backlog-driven agile outer loop"
            ),
        )

        for prompt in prompts:
            with self.subTest(prompt=prompt):
                python_result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(
                    python_result.returncode,
                    0,
                    python_result.stdout + python_result.stderr,
                )
                python_decision = json.loads(python_result.stdout)
                self.assertIn("adaptive-improvement-loop", python_decision["skills"])
                self.assertIn(
                    "adaptive-improvement-loop", python_decision["matched_skills"]
                )
                self.assertIn(
                    "adaptive-improvement-loop", python_decision["active_skills"]
                )
                self.assertNotEqual(
                    python_decision["evidence"], "mode=repo-changing;matched=none"
                )

    def test_prompt_routes_root_design_followup_to_task_routing(self) -> None:
        """Broad follow-up redesign prompts should not fall through to matched=none."""
        result = self.run_route(
            "--prompt",
            "$task-routing 根本の設計から見直してください",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["mode"], "repo-changing")
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertNotIn("comprehensive-development", decision["matched_skills"])
        self.assertNotIn("change-review", decision["matched_skills"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_routes_agent_growth_responsibility_migration(self) -> None:
        """Agent-growth responsibility migration should route to repair skills."""
        prompt = (
            "$task-routing $agent-log-analysis $structure-refactor $comprehensive-development $agent-learning "
            "エージェントの成長のために欠落しているスキル・動線，ツールを探索して実装し，"
            "AGENTS.md と skill の重複を削って skill 側へ責務移行する"
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        for skill in (
            "task-routing",
            "agent-log-analysis",
            "structure-refactor",
            "comprehensive-development",
            "agent-learning",
        ):
            self.assertIn(skill, python_decision["matched_skills"])
            self.assertIn(skill, python_decision["skills"])
        self.assertIn("task-routing", python_decision["active_skills"])
        self.assertIn("agent-log-analysis", python_decision["active_skills"])
        self.assertIn("structure-refactor", python_decision["active_skills"])
        self.assertIn("comprehensive-development", python_decision["active_skills"])
        self.assertIn("agent-learning", python_decision["active_skills"])
        self.assertNotEqual(
            python_decision["evidence"], "mode=repo-changing;matched=none"
        )

    def test_prompt_routes_repo_wide_responsibility_deduplication(self) -> None:
        """Repo-wide over-splitting and responsibility overlap should route to structure repair."""
        prompt = "$structure-refactor $comprehensive-development レポ全体をレビューしながら過剰分割，責務重複を排除してください"
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertIn("structure-refactor", python_decision["matched_skills"])
        self.assertIn("structure-refactor", python_decision["active_skills"])
        self.assertIn("comprehensive-development", python_decision["matched_skills"])
        self.assertIn("comprehensive-development", python_decision["active_skills"])
        self.assertNotEqual(
            python_decision["evidence"], "mode=repo-changing;matched=none"
        )

    def test_prompt_routes_settings_skill_duplicate_management(self) -> None:
        """Settings and skill duplicate-management prompts should not fall through."""
        prompts = (
            "$task-routing $structure-refactor 設定，スキルの二重管理を洗い出して，修正してください",
            "$task-routing $structure-refactor .codex/.agents と skill catalog の ownership を直して",
        )

        for prompt in prompts:
            with self.subTest(prompt=prompt):
                result = self.run_route("--prompt", prompt, "--format", "json")

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                for skill in (
                    "task-routing",
                    "structure-refactor",
                ):
                    self.assertIn(skill, decision["matched_skills"])
                    self.assertIn(skill, decision["active_skills"])
                self.assertNotIn("agent-canon-update", decision["matched_skills"])
                self.assertNotIn("agent-canon-update", decision["active_skills"])
                self.assertNotEqual(
                    decision["evidence"], "mode=repo-changing;matched=none"
                )

    def test_prompt_routes_all_skill_native_tool_route_repair(self) -> None:
        """All-skill native tool route repair should not fall through."""
        prompt = (
            "$task-routing $structure-refactor $comprehensive-development $agent-learning "
            "スキル内で明示的にツールの起動コマンドが書いていないから，"
            "ミスることが多発しています．すべてのスキルを修正してください"
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        for skill in (
            "task-routing",
            "structure-refactor",
            "comprehensive-development",
            "agent-learning",
        ):
            self.assertIn(skill, python_decision["matched_skills"])
            self.assertIn(skill, python_decision["skills"])
        self.assertIn("task-routing", python_decision["active_skills"])
        self.assertIn("structure-refactor", python_decision["active_skills"])
        self.assertIn("comprehensive-development", python_decision["active_skills"])
        self.assertIn("agent-learning", python_decision["active_skills"])
        self.assertNotEqual(
            python_decision["evidence"], "mode=repo-changing;matched=none"
        )

    def test_prompt_routes_repo_refactor_and_personal_codex_to_structure_refactor(
        self,
    ) -> None:
        """Repo-refactor and ~/.codex boundary prompts should route deterministically."""
        result = self.run_route(
            "--prompt",
            "$structure-refactor レポのリファクタスキルを定義して ~/.codex も見て修正して",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["mode"], "repo-changing")
        self.assertIn("structure-refactor", decision["matched_skills"])
        self.assertIn("structure-refactor", decision["active_skills"])

    def test_prompt_routes_parent_repo_specific_skill_lane_design(self) -> None:
        """Parent-repo-specific skill lane design should reach routing and structure."""
        result = self.run_route(
            "--prompt",
            "$task-routing $structure-refactor 親レポに固有スキルを置けるようにする設計修正",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("structure-refactor", decision["matched_skills"])
        self.assertNotIn("environment-maintenance", decision["matched_skills"])
        self.assertNotIn("environment-maintenance", decision["active_skills"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_repo_refactor_name_alias_routes_to_structure_area(self) -> None:
        """Proposed repo/refactor helper names should not create a new public skill."""
        result = self.run_route("--name", "repo_refactor_skill.py")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("CANONICAL_AREA=structure", result.stdout)
        self.assertIn("CANONICAL_SKILL=task-routing", result.stdout)

        slash_result = self.run_route("--name", "repo/refactor")
        self.assertEqual(
            slash_result.returncode, 0, slash_result.stdout + slash_result.stderr
        )
        self.assertIn("CANONICAL_AREA=structure", slash_result.stdout)

    def test_structure_review_routes_to_structure_refactor(self) -> None:
        """Structure review weakness should route to the structure refactor skill."""
        result = self.run_route(
            "--prompt",
            "$structure-refactor 構造のレビュースキルが弱いので見直して",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("structure-refactor", decision["matched_skills"])
        self.assertIn("structure-refactor", decision["active_skills"])

    def test_structure_review_name_alias_routes_to_structure_area(self) -> None:
        """Structure-review aliases should resolve to the structure area."""
        for alias in (
            "structure-review",
            "structure-review-skill",
            "structural-review",
        ):
            with self.subTest(alias=alias):
                result = self.run_route("--name", alias)

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn("CANONICAL_AREA=structure", result.stdout)
                self.assertIn(
                    "CANONICAL_TOOL=tools/bin/agent-canon route --area structure",
                    result.stdout,
                )

    def test_prompt_routes_contextual_routing_redesign_to_architecture_stack(
        self,
    ) -> None:
        """Routing-context redesign prompts should activate the broader review stack."""
        result = self.run_route(
            "--prompt",
            (
                "$task-routing $comprehensive-development $structure-planning $change-review "
                "スキルとツールのルーティングを根本の設計から見直し、"
                "全体レビューして修正し、構造解析も行う"
            ),
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertEqual(decision["mode"], "repo-changing")
        self.assertIn("task-routing", decision["matched_skills"])
        self.assertIn("comprehensive-development", decision["matched_skills"])
        self.assertIn("structure-planning", decision["matched_skills"])
        self.assertIn("change-review", decision["matched_skills"])
        self.assertNotEqual(decision["evidence"], "mode=repo-changing;matched=none")

    def test_prompt_does_not_route_standalone_toolcall_work_to_log_analysis(
        self,
    ) -> None:
        """Standalone ToolCall implementation text should not imply log analysis."""
        result = self.run_route(
            "--prompt",
            "Implement ToolCall parser support in the runtime adapter",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertNotIn("agent-log-analysis", decision["skills"])
        self.assertNotIn("agent-log-analysis", decision["matched_skills"])

    def test_diagnosis_prompt_returns_a_read_only_candidate(self) -> None:
        cases = (
            (
                "eval-case の夜間出力でタブの代わりにカンマが出ます。再現して、原因と直す箇所を確認してください。",
                ["dependency-analysis"],
            ),
            ("eval-case の出力形式を説明してください。", []),
        )
        for prompt, candidates in cases:
            with self.subTest(prompt=prompt):
                result = self.run_route(
                    "--prompt", prompt, "--mode", "routing-only", "--format", "json"
                )

                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                decision = json.loads(result.stdout)
                self.assertEqual(decision["mode"], "routing-only")
                self.assertEqual(decision["matched_skills"], [])
                self.assertNotIn("dependency-analysis", decision["active_skills"])
                self.assertEqual(decision["related_skill_candidates"], candidates)

    def test_prompt_routes_only_explicit_public_skill_names(self) -> None:
        """Mentioned Skill IDs remain inactive unless invocation syntax is used."""
        mentioned = self.run_route(
            "--prompt",
            "md-style-check と agent-learning の routing gap を直して",
            "--format",
            "json",
        )

        self.assertEqual(mentioned.returncode, 0, mentioned.stdout + mentioned.stderr)
        decision = json.loads(mentioned.stdout)
        self.assertEqual(decision["matched_skills"], [])
        self.assertNotIn("md-style-check", decision["active_skills"])
        self.assertNotIn("agent-learning", decision["active_skills"])

        result = self.run_route(
            "--prompt",
            "$md-style-check $agent-learning routing gap",
            "--format",
            "json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("md-style-check", decision["skills"])
        self.assertIn("agent-learning", decision["skills"])
        self.assertIn("md-style-check", decision["matched_skills"])
        self.assertIn("agent-learning", decision["matched_skills"])

    def test_comprehensive_tasks_project_cross_module_handoff_guidance(self) -> None:
        """T11/T12 inherit the conditional dependency-resolution prompt."""
        alignment = subprocess.run(
            [
                str(AGENT_CANON_CLI),
                "check-agent-runtime-alignment",
                "--root",
                str(PROJECT_ROOT),
            ],
            cwd=PROJECT_ROOT,
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(alignment.returncode, 0, alignment.stdout + alignment.stderr)
        catalog = yaml.safe_load(
            (PROJECT_ROOT / "agents/task_catalog.yaml").read_text(encoding="utf-8")
        )
        family = next(
            family
            for family in catalog["workflow_families"]
            if family["id"] == "comprehensive_development"
        )
        rendered = json.dumps(family["subagent_prompt"], ensure_ascii=False)
        self.assertIn("involved Git-root/module count", rendered)
        self.assertIn("dependency-repository consumer", rendered)
        self.assertIn("dependency DAG", rendered)
        for marker in (
            "involved-root identities",
            "edge kinds",
            "topological order",
            "dependency scope / reuse facts",
            "common validation obligations",
            "role / module's `allowed_paths`",
            "`do_not_read`",
            "write scope",
            "exact validation commands",
        ):
            self.assertIn(marker, rendered)
        self.assertEqual(
            [
                task["family"]
                for task in catalog["tasks"]
                if task["id"] in ("T11", "T12")
            ],
            ["comprehensive_development", "comprehensive_development"],
        )

    def test_prompt_route_invalid_catalog_fails_structured(self) -> None:
        """Invalid catalog routing should return a structured router error."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            catalog = root / "agents" / "skills" / "catalog.yaml"
            catalog.parent.mkdir(parents=True)
            catalog.write_text(
                "\n".join(
                    [
                        "version: 1",
                        "skill_families:",
                        "  - id: task-routing",
                        "    routing:",
                        "      stage_policy: someday",
                        "      reason: bad fixture",
                    ]
                ),
                encoding="utf-8",
            )
            result = self.run_route(
                "--root",
                str(root),
                "--prompt",
                "routing",
                "--format",
                "json",
            )

        self.assertEqual(result.returncode, 2)
        self.assertIn("SKILL_ROUTER_ERROR=", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_prompt_route_malformed_catalog_yaml_fails_structured(self) -> None:
        """Malformed catalog YAML should return a structured router error."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            catalog = root / "agents" / "skills" / "catalog.yaml"
            catalog.parent.mkdir(parents=True)
            (root / "agents/skills/skill-dependencies.yaml").write_text(
                "version: 1\nskill_dependencies: {}\n", encoding="utf-8"
            )
            catalog.write_text("skill_families: [unterminated\n", encoding="utf-8")
            result = self.run_route(
                "--root",
                str(root),
                "--prompt",
                "routing",
                "--format",
                "json",
            )

        self.assertEqual(result.returncode, 2)
        self.assertIn("SKILL_ROUTER_ERROR=", result.stderr)
        self.assertIn("agents/skills/catalog.yaml YAML parse failed", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_prompt_route_duplicate_catalog_skill_fails_structured(self) -> None:
        """Duplicate catalog skill IDs should fail before route selection."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_canonical_skill_fixture(root, ("task-routing", "task-routing"))
            result = self.run_route(
                "--root",
                str(root),
                "--prompt",
                "routing",
                "--format",
                "json",
            )

        self.assertEqual(result.returncode, 2)
        self.assertIn(
            "SKILL_ROUTER_ERROR=duplicate skill catalog id: task-routing", result.stderr
        )
        self.assertNotIn("Traceback", result.stderr)

    def test_prompt_route_unknown_dependency_reference_fails_structured(self) -> None:
        """Dependency metadata should reference public catalog entries."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_canonical_skill_fixture(root)
            dependency_map = root / "agents" / "skills" / "skill-dependencies.yaml"
            dependency_map.write_text(
                "\n".join(
                    [
                        "version: 1",
                        "skill_dependencies:",
                        "  task-routing:",
                        "    responsibility_group: orchestration",
                        "    required_prerequisites: []",
                        "    routing_candidates: []",
                        "    successors:",
                        "      - missing-skill",
                        "    order_constraints: []",
                        "    parallel_independent: []",
                    ]
                )
                + "\n",
                encoding="utf-8",
            )
            result = self.run_route(
                "--root",
                str(root),
                "--prompt",
                "routing",
                "--format",
                "json",
            )

        self.assertEqual(result.returncode, 2)
        self.assertIn(
            "skill-dependency-map-unknown-reference:task-routing:successors:missing-skill",
            result.stderr,
        )
        self.assertNotIn("Traceback", result.stderr)

    def test_prompt_routes_formatter_adjacent_checks_to_markdown_style(self) -> None:
        """Formatter-adjacent check complaints should route to Markdown style checks."""
        result = self.run_route(
            "--prompt",
            "$md-style-check フォーマッタ系の周辺チェックを通してすらないことが多い",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("md-style-check", decision["skills"])
        self.assertIn("md-style-check", decision["matched_skills"])

    def test_prompt_routes_prose_reasoning_graph(self) -> None:
        """Prose graph requests should route to the public graph skill."""
        result = self.run_route(
            "--prompt",
            "$prose-reasoning-graph 既存文章を文章構造グラフにして段落接続と統合 rewrite packet を作りたい",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("prose-reasoning-graph", decision["skills"])
        self.assertIn("prose-reasoning-graph", decision["matched_skills"])

    def test_prompt_routes_explicit_prose_reasoning_graph(self) -> None:
        """Explicit public graph skill mention should route directly."""
        result = self.run_route(
            "--prompt",
            "$prose-reasoning-graph で既存文章を解析して",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("prose-reasoning-graph", decision["skills"])
        self.assertIn("prose-reasoning-graph", decision["matched_skills"])

    def test_prompt_routes_pr_processing(self) -> None:
        """PR queue work should route to the public PR processing skill."""
        result = self.run_route(
            "--prompt",
            "$pr-processing PRの処理をスキル化して、conflict 解消と Issue triage まで扱って",
            "--format",
            "json",
        )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        decision = json.loads(result.stdout)
        self.assertIn("pr-processing", decision["skills"])
        self.assertIn("pr-processing", decision["matched_skills"])

    def test_prompt_routes_pr_skill_scan_routing_refactor(self) -> None:
        """PR intake followed by skill scan and routing refactor should not fall through."""
        prompt = (
            "$pr-processing $task-routing $refactor-loop PRをすべて取り込み、その後、Skillを一つずつ走査し"
            "ルーティングも含めてリファクタリング。実装時の抽象化不足も修正対象。"
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        for skill in ("task-routing", "pr-processing", "refactor-loop"):
            self.assertIn(skill, python_decision["matched_skills"])
            self.assertIn(skill, python_decision["active_skills"])
        self.assertNotEqual(
            python_decision["evidence"], "mode=repo-changing;matched=none"
        )

    def test_prompt_routes_english_unneeded_numerical_tests_to_test_design(
        self,
    ) -> None:
        """English unneeded numerical-test prompts should route to test design."""
        prompt = "Stop adding unnecessary numerical tests; use the testing gate"
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertNotIn("test-design", python_decision["matched_skills"])
        self.assertNotIn("test-design", python_decision["active_skills"])

    def test_prompt_routes_failed_validation_to_owning_repair_surface(
        self,
    ) -> None:
        """Failed validation prompts should not make test design the active owner."""
        prompt = (
            "Tests are failing; do not delete tests or weaken oracles just to pass. "
            "Diagnose the failing contract first."
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertNotIn("codex-task-workflow", python_decision["matched_skills"])
        self.assertNotIn("test-design", python_decision["matched_skills"])
        self.assertIn("agent-orchestration", python_decision["active_skills"])

    def test_prompt_routes_oracle_spec_mismatch_to_test_design(self) -> None:
        """Oracle/spec mismatch prompts should still activate test-design."""
        prompt = (
            "$test-design The test oracle has a spec mismatch; update the test design."
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertIn("test-design", python_decision["matched_skills"])
        self.assertIn("test-design", python_decision["active_skills"])

    def test_prompt_skill_route_schema_and_wave_fields(self) -> None:
        """Prompt routing should emit the route-owned schema and wave fields."""
        prompt = (
            "スキルとツールのルーティングを根本の設計から見直し、"
            "マルチエージェントでログのレポートを残す"
        )
        python_result = self.run_route("--prompt", prompt, "--format", "json")

        self.assertEqual(
            python_result.returncode, 0, python_result.stdout + python_result.stderr
        )
        python_decision = json.loads(python_result.stdout)
        self.assertEqual(python_decision["schema"], "agent_canon.route.skill_route.v1")
        self.assertEqual(python_decision["route"], "skill-selection")
        for key in ("active_skills", "deferred_skills", "matched_skills"):
            self.assertIsInstance(python_decision[key], list)

    def test_unknown_name_fails_closed(self) -> None:
        """Unknown aliases should be explicit failures."""
        result = self.run_route("--name", "unknown_super_router.py")

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("STATUS=unknown", result.stdout)

    def test_unknown_markdown_does_not_suggest_skill(self) -> None:
        """Markdown output should not imply a canonical skill for unknown names."""
        result = self.run_route(
            "--name", "unknown_super_router.py", "--format", "markdown"
        )

        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(
            "| `unknown_super_router.py` | `unknown` | `` | `` | `` |", result.stdout
        )

    def test_json_list_is_parseable(self) -> None:
        """JSON list output should be usable by other tools."""
        result = self.run_route("--list", "--format", "json")

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        rows = json.loads(result.stdout)
        areas = {row["key"] for row in rows}
        self.assertIn("checks", areas)
        self.assertIn("search", areas)
        self.assertIn("surface", areas)


class CapabilityRouteTest(unittest.TestCase):
    """Exercise explicit capability routing and its immutable envelopes."""

    def run_route(self, *args: str) -> subprocess.CompletedProcess[str]:
        """Run the native route selector with arguments for one route test."""
        return subprocess.run(
            [str(AGENT_CANON_CLI), "route", *args],
            cwd=PROJECT_ROOT,
            env=_route_environment(args),
            check=False,
            capture_output=True,
            text=True,
        )

    def write_catalog(
        self,
        root: Path,
        entries: str,
    ) -> Path:
        """Write a minimal capability catalog fixture."""
        path = root / "agents" / "skills" / "catalog.yaml"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            "\n".join(
                [
                    "version: 1",
                    "skill_families:",
                    entries,
                ]
            )
            + "\n",
            encoding="utf-8",
        )
        skill_ids = [
            line.strip()[len("- id: ") :]
            for line in entries.splitlines()
            if line.startswith("  - id: ")
        ]
        dependency_lines = ["version: 1", "skill_dependencies:"]
        for skill_id in skill_ids:
            dependency_lines.extend(
                [
                    f"  {skill_id}:",
                    "    responsibility_group: fixture",
                    "    required_prerequisites: []",
                    "    routing_candidates: []",
                    "    successors: []",
                    "    order_constraints: []",
                    "    parallel_independent: []",
                ]
            )
        self.write_dependency_map(root, "\n".join(dependency_lines[2:]))
        schema_root = root / "schemas" / "agent-canon"
        schema_root.mkdir(parents=True, exist_ok=True)
        for schema in (
            "skill-catalog.schema.json",
            "skill-dependencies.schema.json",
            "tool-catalog.schema.json",
            "yamllint.yaml",
        ):
            shutil.copyfile(
                PROJECT_ROOT / "schemas" / "agent-canon" / schema, schema_root / schema
            )
        tools_root = root / "tools"
        tools_root.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(
            PROJECT_ROOT / "tools" / "catalog.yaml", tools_root / "catalog.yaml"
        )
        return path

    def write_dependency_map(self, root: Path, body: str) -> Path:
        """Write one dependency dictionary fixture."""
        path = root / "agents" / "skills" / "skill-dependencies.yaml"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(
            "\n".join(["version: 1", "skill_dependencies:", body]) + "\n",
            encoding="utf-8",
        )
        return path

    def test_native_capability_route_matches_frozen_python_cli_outputs(self) -> None:
        """The Rust route matches the frozen old CLI on exact inputs and streams."""
        golden = json.loads(CAPABILITY_ROUTE_GOLDEN.read_text(encoding="utf-8"))
        self.assertEqual(golden["source"], "cdf54b674130cd9b058e6848b8fd815b6ea8bfa6")
        self.assertEqual(
            golden["route_sha256"],
            "4a5354289bb29a0a2d21da08b03c6b9f59ec52b274845086f91407c133931d86",
        )
        self.assertEqual(
            golden["capability_sha256"],
            "4d92beaa59e7ea03503a2cc1498b84d267dd5eb49e80e41228fbb3e69d112f6b",
        )
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for input_file in golden["input_files"]:
                path = root / input_file["path"]
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(input_file["text"], encoding="utf-8")
            for case in golden["cases"]:
                with self.subTest(case=case["name"]):
                    arguments = tuple(
                        value.replace("<ROOT>", str(root)) for value in case["argv"]
                    )
                    result = self.run_route(*arguments)
                    self.assertEqual(result.returncode, case["exit"])
                    self.assertEqual(result.stdout, case["stdout"])
                    self.assertEqual(result.stderr, case["stderr"])

    def capability_entry(
        self,
        skill: str = "oop-type-design",
        capability_id: str = "oop_type_design",
        *,
        owner: str = "pre_implementation_oop_type_design",
        extra: str = "",
    ) -> str:
        """Return one minimal capability family entry."""
        return "\n".join(
            [
                f"  - id: {skill}",
                "    purpose: Capability fixture.",
                f"    canonical_doc: agents/skills/{skill}.md",
                f"    shim: .codex/personal/skills/{skill}/SKILL.md",
                "    discovery:",
                f"      name: {skill}",
                "      description: Capability fixture.",
                "    routing:",
                "      stage_policy: active",
                "      reason: capability fixture",
                "      capabilities:",
                f"        - id: {capability_id}",
                f"          owner: {owner}",
                "          phase: pre_implementation_design",
                "          activation: explicit_capability",
                "          exclusive: true",
                *(extra.splitlines() if extra else []),
            ]
        )

    def assert_failure_code(
        self,
        result: subprocess.CompletedProcess[str],
        code: str,
        *,
        output_format: str = "json",
    ) -> dict[str, object] | str:
        """Assert the fixed capability failure envelope."""
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        if output_format == "json" and result.stdout.lstrip().startswith("{"):
            payload = json.loads(result.stdout)
            self.assertEqual(payload["status"], "fail")
            self.assertEqual(payload["error_code"], code)
            return payload
        if output_format == "markdown":
            self.assertIn("- Status: `fail`", result.stdout)
            self.assertIn(f"- Error code: `{code}`", result.stdout)
        else:
            self.assertIn("CAPABILITY_ROUTE_STATUS=fail", result.stdout)
            self.assertIn(f"CAPABILITY_ERROR_CODE={code}", result.stdout)
        return result.stdout

    def assert_route_source_root_failure(
        self,
        result: subprocess.CompletedProcess[str],
        code: str,
    ) -> None:
        """Assert typed root-resolution failure from route entry."""
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn(f"ROUTE_SOURCE_ROOT_FAILURE={code}", result.stderr)

    def test_skill_dependency_schema_rejects_unknown_skill(self) -> None:
        """Dependency owner rejects references absent from the catalog."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_catalog(
                root,
                "\n".join(
                    [
                        "  - id: task-routing",
                        "    purpose: Fixture.",
                        "    canonical_doc: agents/skills/task-routing.md",
                        "    shim: .codex/personal/skills/task-routing/SKILL.md",
                        "    discovery:",
                        "      name: task-routing",
                        "      description: Fixture.",
                    ]
                ),
            )
            self.write_dependency_map(
                root,
                "\n".join(
                    [
                        "  task-routing:",
                        "    responsibility_group: fixture",
                        "    required_prerequisites: []",
                        "    routing_candidates: []",
                        "    successors:",
                        "      - missing-skill",
                        "    order_constraints: []",
                        "    parallel_independent: []",
                    ]
                ),
            )
            result = self.run_route(
                "--root", str(root), "--prompt", "$task-routing", "--format", "json"
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(
                "skill-dependency-map-unknown-reference", result.stdout + result.stderr
            )

    def test_skill_dependency_schema_rejects_self_reference(self) -> None:
        """Dependency owner rejects self-referential relations."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_catalog(
                root,
                "\n".join(
                    [
                        "  - id: task-routing",
                        "    purpose: Fixture.",
                        "    canonical_doc: agents/skills/task-routing.md",
                        "    shim: .codex/personal/skills/task-routing/SKILL.md",
                        "    discovery:",
                        "      name: task-routing",
                        "      description: Fixture.",
                    ]
                ),
            )
            self.write_dependency_map(
                root,
                "\n".join(
                    [
                        "  task-routing:",
                        "    responsibility_group: fixture",
                        "    required_prerequisites: []",
                        "    routing_candidates: []",
                        "    successors: []",
                        "    order_constraints: []",
                        "    parallel_independent:",
                        "      - task-routing",
                    ]
                ),
            )
            result = self.run_route(
                "--root", str(root), "--prompt", "$task-routing", "--format", "json"
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(
                "skill-dependency-map-self-reference", result.stdout + result.stderr
            )

    def test_capability_route_selects_oop_type_design(self) -> None:
        """The explicit capability selects exactly the approved owner route."""
        result = self.run_route("--capability", "oop_type_design", "--format", "json")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(payload["schema"], "agent_canon.route.capability_route.v1")
        self.assertEqual(payload["matches"][0]["skill"], "oop-type-design")
        self.assertEqual(
            payload["matches"][0]["owner"], "pre_implementation_oop_type_design"
        )
        self.assertEqual(payload["matches"][0]["phase"], "pre_implementation_design")
        self.assertEqual(payload["matches"][0]["activation"], "explicit_capability")
        self.assertTrue(payload["matches"][0]["exclusive"])

    def test_parent_repository_audit_requires_explicit_capability(self) -> None:
        """Audit keywords remain inert until the capability is explicit."""
        prompt_result = self.run_route(
            "--prompt", "repository audit repair", "--format", "json"
        )
        self.assertEqual(
            prompt_result.returncode, 0, prompt_result.stdout + prompt_result.stderr
        )
        prompt_payload = json.loads(prompt_result.stdout)
        self.assertNotIn("parent-repository-audit", prompt_payload["matched_skills"])
        self.assertNotIn("parent-repository-audit", prompt_payload["active_skills"])

        capability_result = self.run_route(
            "--capability", "parent_repository_audit", "--format", "json"
        )
        self.assertEqual(
            capability_result.returncode,
            0,
            capability_result.stdout + capability_result.stderr,
        )
        capability_payload = json.loads(capability_result.stdout)
        self.assertEqual(
            capability_payload["matches"][0]["activation"], "explicit_capability"
        )
        self.assertIn("parent-repository-audit", capability_payload["active_skills"])

    def test_capability_route_rejects_multiple_capabilities(self) -> None:
        """The first capability version does not arbitrate multiple IDs."""
        result = self.run_route(
            "--capability",
            "oop_type_design",
            "--capability",
            "other_capability",
        )
        self.assert_failure_code(result, "multiple-capabilities-not-supported")

    def test_capability_route_rejects_conflicting_prompt_input(self) -> None:
        """Capability mode cannot combine with prompt input."""
        result = self.run_route("--capability", "oop_type_design", "--prompt", "design")
        self.assert_failure_code(result, "capability-input-conflict:--prompt")

    def test_capability_route_rejects_bare_changed_flag(self) -> None:
        """A bare changed flag remains a capability conflict."""
        result = self.run_route("--capability", "oop_type_design", "--changed")
        self.assert_failure_code(result, "capability-input-conflict:--changed")

    def test_capability_route_rejects_missing_option_value(self) -> None:
        """A missing capability value uses the text fallback envelope."""
        result = self.run_route("--capability")
        self.assert_failure_code(
            result, "missing-capability-value", output_format="text"
        )

    def test_capability_route_rejects_option_looking_capability_value(self) -> None:
        """An option token cannot become a capability ID."""
        result = self.run_route("--capability", "--format", "json")
        self.assert_failure_code(
            result, "missing-capability-value", output_format="text"
        )

    def test_capability_route_rejects_unsupported_option(self) -> None:
        """Unknown raw options fail closed before argparse."""
        result = self.run_route("--capability", "oop_type_design", "--unsupported")
        self.assert_failure_code(result, "capability-unsupported-option:--unsupported")

    def test_capability_route_rejects_missing_root_value(self) -> None:
        """A missing custom-root value has a fixed preflight code."""
        result = self.run_route("--capability", "oop_type_design", "--root")
        self.assert_failure_code(result, "missing-root-value")

    def test_capability_route_accepts_root_equals_form(self) -> None:
        """The equals form resolves the supplied root before matching."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_catalog(root, self.capability_entry())
            result = self.run_route(
                f"--root={root}",
                "--capability=oop_type_design",
                "--format=json",
            )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            json.loads(result.stdout)["matches"][0]["skill"], "oop-type-design"
        )

    def test_capability_route_rejects_missing_format_value(self) -> None:
        """A missing format value uses text output."""
        result = self.run_route("--capability", "oop_type_design", "--format")
        self.assert_failure_code(result, "missing-format-value", output_format="text")

    def test_capability_route_rejects_missing_mode_value(self) -> None:
        """A missing mode value uses repo-changing output."""
        result = self.run_route("--capability", "oop_type_design", "--mode")
        self.assert_failure_code(result, "missing-mode-value", output_format="text")

    def test_capability_route_rejects_missing_risk_value(self) -> None:
        """A missing risk value is rejected before catalog load."""
        result = self.run_route("--capability", "oop_type_design", "--risk")
        self.assert_failure_code(result, "missing-risk-value")

    def test_capability_route_rejects_forbidden_value_option(self) -> None:
        """A forbidden value-taking option reports its canonical flag."""
        result = self.run_route("--capability", "oop_type_design", "--name")
        self.assert_failure_code(result, "capability-input-conflict:--name")

    def test_capability_route_rejects_invalid_format(self) -> None:
        """Invalid formats preserve the raw code and use text output."""
        result = self.run_route("--capability", "oop_type_design", "--format", "xml")
        self.assert_failure_code(
            result, "invalid-capability-format:xml", output_format="text"
        )

    def test_capability_route_rejects_invalid_mode(self) -> None:
        """Invalid modes preserve the raw code and use the non-write fallback."""
        result = self.run_route("--capability", "oop_type_design", "--mode", "other")
        self.assert_failure_code(
            result, "invalid-capability-mode:other", output_format="text"
        )
        self.assertIn("CAPABILITY_MODE=routing-only", result.stdout)

    def test_capability_route_rejects_risk_conflict(self) -> None:
        """Non-focused risk values are outside capability mode."""
        result = self.run_route("--capability", "oop_type_design", "--risk", "large")
        self.assert_failure_code(result, "capability-risk-conflict")

    def test_capability_root_uses_default_catalog_when_omitted(self) -> None:
        """Omitting root uses the current repository catalog."""
        result = self.run_route("--capability", "oop_type_design", "--format", "json")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            json.loads(result.stdout)["capability_ids"], ["oop_type_design"]
        )

    def test_capability_root_loads_catalog_from_resolved_root(self) -> None:
        """A custom root owns both capability and related-rule loading."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_catalog(
                root, self.capability_entry("custom-skill", "custom_capability")
            )
            result = self.run_route(
                "--root",
                str(root),
                "--capability",
                "custom_capability",
                "--format",
                "json",
            )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual(
            json.loads(result.stdout)["matches"][0]["skill"], "custom-skill"
        )

    def test_capability_root_rejects_missing_path(self) -> None:
        """A missing root is a typed root failure."""
        result = self.run_route(
            "--root",
            "/tmp/agentcanon-capability-root-does-not-exist",
            "--capability",
            "oop_type_design",
        )
        self.assert_route_source_root_failure(result, "agent_canon_source_root_missing")

    def test_capability_root_rejects_non_directory(self) -> None:
        """A file root is not accepted as a repository root."""
        with tempfile.NamedTemporaryFile() as file:
            result = self.run_route(
                "--root", file.name, "--capability", "oop_type_design"
            )
        self.assert_route_source_root_failure(result, "agent_canon_source_root_missing")

    def test_capability_root_rejects_missing_catalog(self) -> None:
        """A custom root without a catalog fails closed."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            result = self.run_route(
                "--root", tmp_dir, "--capability", "oop_type_design"
            )
        self.assert_route_source_root_failure(result, "agent_canon_source_root_missing")

    def test_capability_root_rejects_invalid_catalog(self) -> None:
        """Malformed YAML at a custom root is a typed root failure."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            catalog = root / "agents" / "skills" / "catalog.yaml"
            catalog.parent.mkdir(parents=True)
            catalog.write_text("skill_families: [unterminated\n", encoding="utf-8")
            result = self.run_route(
                "--root", tmp_dir, "--capability", "oop_type_design"
            )
        self.assert_failure_code(result, "capability-root-catalog-invalid")

    def test_capability_catalog_rejects_unknown_field(self) -> None:
        """An unknown capability record field is rejected."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            self.write_catalog(
                root, self.capability_entry(extra="          extra: true")
            )
            result = self.run_route(
                "--root", str(root), "--capability", "oop_type_design"
            )
        self.assert_failure_code(result, "capability-root-catalog-invalid")

    def test_capability_route_failure_preserves_exact_error_fields(self) -> None:
        """Failure decisions keep the stable schema and empty match fields."""
        result = self.run_route(
            "--capability", "unknown_capability", "--format", "json"
        )
        payload = self.assert_failure_code(
            result, "unknown-capability:unknown_capability"
        )
        self.assertEqual(payload["schema"], "agent_canon.route.capability_route.v1")
        self.assertEqual(payload["matches"], [])
        self.assertEqual(payload["skills"], [])
        self.assertEqual(payload["related_skills"], {})

    def test_capability_route_invalid_format_uses_text_fallback(self) -> None:
        """Invalid format diagnostics are rendered in text mode."""
        result = self.run_route("--capability", "unknown_capability", "--format", "xml")
        self.assert_failure_code(
            result, "invalid-capability-format:xml", output_format="text"
        )
        self.assertTrue(result.stdout.startswith("CAPABILITY_ROUTE_SCHEMA="))

    def test_prompt_does_not_keyword_activate_oop_type_design(self) -> None:
        """Prompt mode preserves v1 behavior and does not keyword-activate the skill."""
        result = self.run_route(
            "--prompt",
            "Design OOP type boundaries before implementation.",
            "--format",
            "json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        payload = json.loads(result.stdout)
        self.assertNotIn("oop-type-design", payload["skills"])

    def test_native_capability_json_preserves_related_skill_order(self) -> None:
        """The native envelope preserves related candidates and deferred order."""
        result = self.run_route(
            "--capability",
            "oop_type_design",
            "--mode",
            "repo-changing",
            "--format",
            "json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        payload = json.loads(result.stdout)
        self.assertEqual(
            payload["skills"],
            ["agent-orchestration", "codex-task-workflow", "oop-type-design"],
        )
        self.assertEqual(
            payload["active_skills"], ["agent-orchestration", "oop-type-design"]
        )
        self.assertEqual(payload["deferred_skills"], ["codex-task-workflow"])
        self.assertEqual(
            payload["related_skills"]["oop-type-design"],
            [
                "python-review",
                "cpp-review",
                "oop-readability-check",
            ],
        )


if __name__ == "__main__":
    unittest.main()
