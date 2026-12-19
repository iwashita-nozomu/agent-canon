# @dependency-start
# contract test
# responsibility Tests Codex agent role eval automation.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs native producer
# upstream design ../../eval/definitions/README.md role eval contract
# upstream reference ../fixtures/model_profiles/README.md role expectation source map
# @dependency-end
"""Tests for Codex agent role eval automation."""

from __future__ import annotations

from collections import Counter
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

if sys.version_info >= (3, 11):
    import tomllib
else:
    import tomli as tomllib

import yaml

PROJECT_ROOT = Path(__file__).resolve().parents[2]
SCRIPT = PROJECT_ROOT / "tools" / "bin" / "agent-canon"
sys.path.insert(0, str(PROJECT_ROOT / "tools" / "agent_tools"))


FIRST_RUNTIME_TOKENS = 100
FIRST_RUNTIME_LATENCY_MS = 25
SECOND_RUNTIME_TOKENS = 50
SECOND_RUNTIME_LATENCY_MS = 15
EXPECTED_RUNTIME_TOKENS = FIRST_RUNTIME_TOKENS + SECOND_RUNTIME_TOKENS


def expected_role_metadata() -> dict[str, dict[str, str | list[str]]]:
    """Read expected role metadata from its source declarations, not generated views."""
    registry = tomllib.loads((PROJECT_ROOT / "agents/model_profiles.toml").read_text())
    registration = tomllib.loads((PROJECT_ROOT / ".codex/config.toml").read_text())[
        "agents"
    ]
    profiles = {profile["id"]: profile for profile in registry["model_profiles"]}
    return {
        role: {
            "name": role,
            "nickname_candidates": [role],
            "description": registration[role]["description"],
            "model": profiles[binding]["model"],
            "model_reasoning_effort": profiles[binding]["reasoning_effort"],
        }
        for role, binding in registry["role_profile_bindings"].items()
    }


def run_eval(*args: str) -> subprocess.CompletedProcess[str]:
    """Run the role eval helper."""
    return subprocess.run(
        [str(SCRIPT), "evaluate-codex-agent-roles", *args],
        cwd=PROJECT_ROOT,
        check=False,
        capture_output=True,
        text=True,
    )


def external_runtime(root: Path) -> Path:
    """Return an explicit runtime directory outside the source fixture."""
    runtime = root.parent / f"{root.name}-agent-canon-runtime"
    runtime.mkdir(parents=True, exist_ok=True)
    return runtime


def copy_eval_root(root: Path) -> None:
    """Copy the runtime surfaces needed by the role evaluator."""
    shutil.copytree(PROJECT_ROOT / ".codex" / "agents", root / ".codex" / "agents")
    (root / ".codex").mkdir(exist_ok=True)
    shutil.copy2(
        PROJECT_ROOT / ".codex" / "config.toml", root / ".codex" / "config.toml"
    )
    (root / "agents").mkdir()
    shutil.copy2(
        PROJECT_ROOT / "agents" / "agents_config.json",
        root / "agents" / "agents_config.json",
    )
    shutil.copy2(
        PROJECT_ROOT / "agents" / "task_catalog.yaml",
        root / "agents" / "task_catalog.yaml",
    )
    shutil.copy2(
        PROJECT_ROOT / "agents" / "model_profiles.toml",
        root / "agents" / "model_profiles.toml",
    )


class CodexAgentRoleEvalTest(unittest.TestCase):
    """Verify Codex custom agent role eval behavior."""

    def test_default_role_eval_passes(self) -> None:
        """The canonical role eval should pass on checked-in agent config."""
        result = run_eval()

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("CODEX_AGENT_ROLE_EVAL=pass", result.stdout)
        self.assertIn("CODEX_AGENT_ROLE_FINDINGS=0", result.stdout)
        self.assertIn("ROLE_RUNTIME_METRICS_STATUS=missing", result.stdout)
        matrix = next(
            line
            for line in result.stdout.splitlines()
            if line.startswith("ROLE_MODEL_MATRIX=")
        )
        self.assertCountEqual(
            matrix.split("=", 1)[1].split(";"),
            [
                f"{role}:{meta['model']}:{meta['model_reasoning_effort']}"
                for role, meta in expected_role_metadata().items()
            ],
        )

    def test_evaluator_policy_is_read_only_and_fresh(self) -> None:
        """The role evaluator rejects an unsafe empirical evaluator policy."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            evaluator = root / ".codex" / "agents" / "skill_evaluator.toml"
            text = evaluator.read_text(encoding="utf-8")
            evaluator.write_text(
                text + '\nsandbox_mode = "read-only"\napproval_policy = "never"\n',
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn("ignored-role-permission-setting-sandbox_mode", result.stdout)
            self.assertIn(
                "ignored-role-permission-setting-approval_policy", result.stdout
            )

    def test_missing_skill_evaluator_toml_is_reported_without_traceback(self) -> None:
        """A copied root reports a missing target TOML as a structured finding."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            (root / ".codex" / "agents" / "skill_evaluator.toml").unlink()

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=registration:skill_evaluator:missing-toml",
                result.stdout,
            )
            self.assertNotIn("Traceback", result.stderr)

    def test_role_candidate_order_comes_from_target_team_config(self) -> None:
        """The native role evaluator rejects a changed canonical candidate order."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            baseline = run_eval("--root", str(root), "--format", "json")
            self.assertEqual(baseline.returncode, 0, baseline.stdout + baseline.stderr)
            team_path = root / "agents" / "agents_config.json"
            team = json.loads(team_path.read_text(encoding="utf-8"))
            implementer = next(
                role
                for role in team["always_on_roles"] + team["specialist_roles"]
                if role["id"] == "implementer"
            )
            implementer["codex_agents"] = ["spark_worker", "worker"]
            team_path.write_text(json.dumps(team, indent=2) + "\n", encoding="utf-8")

            changed = run_eval("--root", str(root), "--format", "json")
            self.assertEqual(changed.returncode, 1)
            self.assertIn("role-candidate-order-expected-", changed.stdout)

    def test_evaluator_grammar_is_packet_driven_and_parent_scored(self) -> None:
        """Evaluator execution is a closed view generated from canonical profile truth."""
        evaluator_path = PROJECT_ROOT / ".codex" / "agents" / "skill_evaluator.toml"
        evaluator_text = evaluator_path.read_text(encoding="utf-8")
        evaluator = tomllib.loads(evaluator_text)
        self.assertIn("generated role view: generated_role_view_v2", evaluator_text)
        for producer_prefix in (
            "agents/skills/",
            "agents/model_profiles.toml",
            "tools/agent_tools/",
            "../../agents/",
            "../../tools/",
        ):
            self.assertNotIn(producer_prefix, evaluator_text)
        expected = expected_role_metadata()["skill_evaluator"]
        self.assertEqual(evaluator["model"], expected["model"])
        self.assertEqual(
            evaluator["model_reasoning_effort"], expected["model_reasoning_effort"]
        )
        self.assertIn(
            "explicit evidence and typed outputs", evaluator["developer_instructions"]
        )
        self.assertNotIn("R<integer>", evaluator_text)
        self.assertNotIn("score_percent=", evaluator_text)

    def test_live_role_views_match_source_for_all_roles(self) -> None:
        """Live generation preserves declared metadata and the handback contract."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir) / "root"
            copy_eval_root(root)
            generated = run_eval(
                "--root",
                str(root),
                "--generate-role-views",
                "--projection",
                "live",
            )
            self.assertEqual(
                generated.returncode, 0, generated.stdout + generated.stderr
            )
            views = {
                path.stem: tomllib.loads(path.read_text(encoding="utf-8"))
                for path in (root / ".codex/agents").glob("*.toml")
            }
        expected = expected_role_metadata()
        self.assertEqual(set(views), set(expected))
        fields = (
            "name",
            "description",
            "nickname_candidates",
            "model",
            "model_reasoning_effort",
        )
        for role_id, golden in expected.items():
            view = views[role_id]
            self.assertEqual(
                {field: view[field] for field in fields},
                {field: golden[field] for field in fields},
                role_id,
            )
            self.assertNotIn("sandbox_mode", view, role_id)
            self.assertNotIn("approval_policy", view, role_id)
            self.assertIn(
                f"You are acting as {role_id}", view["developer_instructions"]
            )
            self.assertIn(
                "new checkout, commit, or check facts",
                view["developer_instructions"],
                role_id,
            )
            if role_id == "reviewer":
                self.assertIn(
                    "without editing repository state or creating commits",
                    view["developer_instructions"],
                )
            if role_id == "test_designer":
                self.assertIn(
                    "without editing repository state or creating commits",
                    view["developer_instructions"],
                )
                self.assertIn(
                    "Do not require a test SHA.", view["developer_instructions"]
                )

    def test_consumer_static_role_views_preserve_assignment_and_handback(self) -> None:
        """Shipped roles receive checkout context and return decision-relevant changes."""
        role_root = PROJECT_ROOT / ".codex/agents"
        self.assertEqual(
            {path.stem for path in role_root.glob("*.toml")},
            set(expected_role_metadata()),
        )
        for role_id in expected_role_metadata():
            path = role_root / f"{role_id}.toml"
            instructions = tomllib.loads(path.read_text(encoding="utf-8"))[
                "developer_instructions"
            ]
            self.assertIn(
                "Use the assignment's checkout_identity", instructions, role_id
            )
            self.assertIn("new checkout, commit, or check facts", instructions, role_id)

    def test_role_eval_rejects_tier_and_service_tier_profile_keys(self) -> None:
        """Repository agent TOMLs must not introduce tier selectors."""
        for key in ("tier", "service_tier"):
            with self.subTest(key=key), tempfile.TemporaryDirectory() as tmp_dir:
                root = Path(tmp_dir)
                copy_eval_root(root)
                worker = root / ".codex" / "agents" / "worker.toml"
                worker.write_text(
                    worker.read_text(encoding="utf-8") + f'\n{key} = "unsupported"\n',
                    encoding="utf-8",
                )

                result = run_eval("--root", str(root))

                self.assertEqual(result.returncode, 1)
                self.assertIn(
                    f"CODEX_AGENT_ROLE_FINDING=schema:worker:unsupported-profile-key-{key}",
                    result.stdout,
                )

    def test_role_eval_rejects_non_explicit_evaluator_registration(self) -> None:
        """The evaluator must be registered only on the explicit evaluation task."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            catalog_path = root / "agents" / "task_catalog.yaml"
            catalog = yaml.safe_load(catalog_path.read_text(encoding="utf-8"))
            comprehensive = next(
                family
                for family in catalog["workflow_families"]
                if family["id"] == "comprehensive_development"
            )
            comprehensive["roles"]["specialists"].append("skill_evaluator")
            t12 = next(task for task in catalog["tasks"] if task["id"] == "T12")
            t12["specialists"].append("skill_evaluator")
            catalog_path.write_text(yaml.safe_dump(catalog), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=registration:skill_evaluator:must-be-only-in-explicit-evaluation-task",
                result.stdout,
            )

    def test_role_eval_rejects_evaluator_in_non_evaluation_family(self) -> None:
        """The role evaluator must enforce the shared family-membership policy."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            catalog_path = root / "agents" / "task_catalog.yaml"
            catalog = yaml.safe_load(catalog_path.read_text(encoding="utf-8"))
            comprehensive = next(
                family
                for family in catalog["workflow_families"]
                if family["id"] == "comprehensive_development"
            )
            comprehensive["roles"]["specialists"].append("skill_evaluator")
            catalog_path.write_text(yaml.safe_dump(catalog), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=routing:comprehensive_development:"
                "skill-evaluator-only-in-skill-evaluation",
                result.stdout,
            )

    def test_routing_rejects_unknown_task_and_default_pack_roles(self) -> None:
        """Unknown roles remain invalid instead of being removed from the evaluation."""
        for source in ("task", "default_pack"):
            with self.subTest(source=source), tempfile.TemporaryDirectory() as tmp_dir:
                root = Path(tmp_dir)
                copy_eval_root(root)
                path = root / "agents" / "task_catalog.yaml"
                catalog = yaml.safe_load(path.read_text(encoding="utf-8"))
                if source == "task":
                    task = next(task for task in catalog["tasks"] if task["id"] == "T1")
                    task["specialists"].append("ghost_role")
                    expected = "not declared in family"
                else:
                    pack = next(
                        pack
                        for pack in catalog["review_packs"]
                        if pack["id"] == "research_perspective_triage"
                    )
                    pack["default_for_tasks"] = ["T1"]
                    pack["specialists"].append("ghost_role")
                    expected = "unknown role: ghost_role"
                path.write_text(yaml.safe_dump(catalog), encoding="utf-8")
                result = run_eval("--root", str(root))
                self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
                self.assertIn(expected, result.stderr)

    def test_routing_rejects_non_string_specialist_entries(self) -> None:
        """Malformed role list items are rejected before role lookup."""
        for source in ("task", "default_pack"):
            with self.subTest(source=source), tempfile.TemporaryDirectory() as tmp_dir:
                root = Path(tmp_dir)
                copy_eval_root(root)
                path = root / "agents" / "task_catalog.yaml"
                catalog = yaml.safe_load(path.read_text(encoding="utf-8"))
                if source == "task":
                    next(task for task in catalog["tasks"] if task["id"] == "T1")[
                        "specialists"
                    ].append(7)
                else:
                    pack = next(
                        pack
                        for pack in catalog["review_packs"]
                        if pack["id"] == "research_perspective_triage"
                    )
                    pack["default_for_tasks"] = ["T1"]
                    pack["specialists"].append(7)
                path.write_text(yaml.safe_dump(catalog), encoding="utf-8")
                result = run_eval("--root", str(root))
                self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
                self.assertIn("entries must be strings", result.stderr)

    def test_runtime_metrics_are_aggregated(self) -> None:
        """Optional JSONL runtime metrics should be summarized by agent."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            runtime = external_runtime(Path(tmp_dir) / "source")
            log_path = runtime / "roles.jsonl"
            log_path.write_text(
                "\n".join(
                    [
                        json.dumps(
                            {
                                "agent": "python_reviewer",
                                "tokens": FIRST_RUNTIME_TOKENS,
                                "latency_ms": FIRST_RUNTIME_LATENCY_MS,
                                "retry_count": 1,
                                "output_used": True,
                            }
                        ),
                        json.dumps(
                            {
                                "agent": "python_reviewer",
                                "total_tokens": SECOND_RUNTIME_TOKENS,
                                "latency_ms": SECOND_RUNTIME_LATENCY_MS,
                                "parent_intervention": True,
                                "format_violation": True,
                            }
                        ),
                    ]
                )
                + "\n",
                encoding="utf-8",
            )

            result = run_eval(
                "--runtime-root", str(runtime), "--runtime-log", str(log_path)
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("ROLE_RUNTIME_METRICS_STATUS=observed", result.stdout)
            self.assertIn(
                f"ROLE_RUNTIME_METRIC=python_reviewer:calls=2:tokens={EXPECTED_RUNTIME_TOKENS}",
                result.stdout,
            )
            self.assertIn("parent_interventions=1", result.stdout)
            self.assertIn("format_violations=1", result.stdout)
            self.assertIn("output_used=1", result.stdout)

    def test_compact_out_limits_stdout_and_writes_summary(self) -> None:
        """Compact mode writes role stats to JSON and keeps stdout bounded."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            runtime = external_runtime(Path(tmp_dir) / "source")
            compact = runtime / "roles.json"

            result = run_eval(
                "--runtime-root", str(runtime), "--compact-out", str(compact)
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn("CODEX_AGENT_ROLE_EVAL=pass", result.stdout)
            self.assertIn("CODEX_AGENT_ROLE_COMPACT_OUT=", result.stdout)
            self.assertNotIn("ROLE_MODEL_MATRIX=", result.stdout)
            payload = json.loads(compact.read_text(encoding="utf-8"))
            self.assertEqual(payload["status"], "pass")
            self.assertEqual(payload["finding_count"], 0)
            self.assertEqual(payload["runtime_metrics_status"], "missing")
            self.assertIsNone(payload["runtime_totals"])
            self.assertEqual(
                payload["model_counts"],
                Counter(
                    str(meta["model"]) for meta in expected_role_metadata().values()
                ),
            )

    def test_empty_runtime_log_reports_missing_metrics(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_dir:
            runtime = external_runtime(Path(tmp_dir) / "source")
            empty_log = runtime / "empty.jsonl"
            empty_log.write_text("\n", encoding="utf-8")
            result = run_eval(
                "--runtime-root", str(runtime), "--runtime-log", str(empty_log)
            )

        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("ROLE_RUNTIME_METRICS_STATUS=missing", result.stdout)
        self.assertNotIn("ROLE_RUNTIME_METRIC=", result.stdout)

    def test_accumulate_writes_role_eval_report(self) -> None:
        """Role evals should accumulate through the shared eval result contract."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            runtime = external_runtime(Path(tmp_dir) / "source")
            results_dir = runtime / "role-results"

            result = run_eval(
                "--runtime-root",
                str(runtime),
                "--accumulate",
                "--results-dir",
                str(results_dir),
                "--run-id",
                "test-run",
            )

            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn(
                "CODEX_AGENT_ROLE_EVAL_RUN_ID=codex-agent-role-eval-", result.stdout
            )
            self.assertIn("CODEX_AGENT_ROLE_EVAL_ACCUMULATED_REPORT=", result.stdout)
            reports = tuple(results_dir.glob("codex-agent-role-eval-*-pass.md"))
            self.assertEqual(len(reports), 1)
            text = reports[0].read_text(encoding="utf-8")
            self.assertIn("CODEX_AGENT_ROLE_EVAL_RUN_ID=codex-agent-role-eval-", text)
            self.assertIn("run_id: `test-run`", text)

    def test_runtime_metrics_report_invalid_numeric_values(self) -> None:
        """Malformed metric values should produce findings instead of tracebacks."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            runtime = external_runtime(Path(tmp_dir) / "source")
            log_path = runtime / "roles.jsonl"
            log_path.write_text(
                json.dumps(
                    {
                        "agent": "python_reviewer",
                        "tokens": "100.5",
                        "latency_ms": "n/a",
                    }
                )
                + "\n",
                encoding="utf-8",
            )

            result = run_eval(
                "--runtime-root", str(runtime), "--runtime-log", str(log_path)
            )

            self.assertEqual(result.returncode, 1)
            self.assertIn("CODEX_AGENT_ROLE_FINDING=runtime-log:", result.stdout)
            self.assertIn("invalid-int-metric", result.stdout)
            self.assertNotIn("Traceback", result.stderr)

    def test_root_argument_uses_target_task_catalog(self) -> None:
        """--root should validate the target checkout's routing, not the script checkout."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            task_catalog = (PROJECT_ROOT / "agents" / "task_catalog.yaml").read_text(
                encoding="utf-8"
            )
            (root / "agents" / "task_catalog.yaml").write_text(
                task_catalog.replace(
                    "family: owner_bounded_change", "family: scoped_change", 1
                ),
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=routing:T1:must-use-owner-bounded-change",
                result.stdout,
            )

    def test_routing_reports_t14_normal_delivery_route(self) -> None:
        """T14 must not use the comprehensive worker/reviewer route."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            catalog_path = root / "agents" / "task_catalog.yaml"
            catalog = yaml.safe_load(catalog_path.read_text(encoding="utf-8"))
            comprehensive = next(
                family
                for family in catalog["workflow_families"]
                if family["id"] == "comprehensive_development"
            )
            comprehensive["roles"]["specialists"].append("skill_evaluator")
            t14 = next(task for task in catalog["tasks"] if task["id"] == "T14")
            t14["family"] = "comprehensive_development"
            catalog_path.write_text(yaml.safe_dump(catalog), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=routing:T14:must-use-skill-evaluation-family",
                result.stdout,
            )

    def test_routing_reports_stale_implementation_role_family(self) -> None:
        """The catalog implementation family must prefer worker."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            catalog_path = root / "agents" / "task_catalog.yaml"
            catalog = yaml.safe_load(catalog_path.read_text(encoding="utf-8"))
            catalog["role_topology_defaults"]["role_families"]["implementation"] = [
                "spark_worker",
                "worker",
            ]
            catalog_path.write_text(yaml.safe_dump(catalog), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "implementation-role-family-order",
                result.stdout,
            )

    def test_routing_reports_t12_overdefault_specialist(self) -> None:
        """T12 should not default evidence-gated specialist roles."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            catalog_path = root / "agents" / "task_catalog.yaml"
            catalog = yaml.safe_load(catalog_path.read_text(encoding="utf-8"))
            t12 = next(task for task in catalog["tasks"] if task["id"] == "T12")
            t12["specialists"].append("python_reviewer")
            catalog_path.write_text(yaml.safe_dump(catalog), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn("t12-overdefault-specialist", result.stdout)

    def test_routing_reports_bad_candidate_order(self) -> None:
        """Ordered codex_agents lists should preserve default candidate semantics."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            config_path = root / "agents" / "agents_config.json"
            config = json.loads(config_path.read_text(encoding="utf-8"))
            implementer = next(
                role
                for role in config["always_on_roles"]
                if role["id"] == "implementer"
            )
            implementer["codex_agents"] = ["spark_worker", "worker"]
            config_path.write_text(json.dumps(config), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn("role-candidate-order", result.stdout)

    def test_routing_rejects_skill_evaluator_candidate_on_ordinary_role(self) -> None:
        """The static evaluator rejects a trailing evaluator fallback."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            config_path = root / "agents" / "agents_config.json"
            config = json.loads(config_path.read_text(encoding="utf-8"))
            experimenter = next(
                role
                for role in config["specialist_roles"]
                if role["id"] == "experimenter"
            )
            experimenter["codex_agents"].append("skill_evaluator")
            config_path.write_text(json.dumps(config), encoding="utf-8")

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=registration:experimenter:"
                "skill-evaluator-candidate-reserved-for-skill-evaluator-role",
                result.stdout,
            )

    def test_spark_profile_effort_must_match_the_role_binding(self) -> None:
        """Spark's low-effort profile must not replace a reviewer's binding."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            explorer = root / ".codex" / "agents" / "explorer.toml"
            effort = expected_role_metadata()["explorer"]["model_reasoning_effort"]
            other = "low" if effort != "low" else "high"
            source = explorer.read_text(encoding="utf-8")
            self.assertEqual(tomllib.loads(source)["model_reasoning_effort"], effort)
            explorer.write_text(
                source.replace(
                    f'model_reasoning_effort = "{effort}"',
                    f'model_reasoning_effort = "{other}"',
                ),
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=profile-attribution:explorer:"
                "runtime-view-divergence",
                result.stdout,
            )
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=model-settings:explorer:"
                f"expected-{effort}-reasoning",
                result.stdout,
            )

    def test_review_role_profile_effort_must_match_binding(self) -> None:
        """A reviewer cannot use the evaluator's medium-effort profile."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            python_reviewer = root / ".codex" / "agents" / "python_reviewer.toml"
            effort = expected_role_metadata()["python_reviewer"][
                "model_reasoning_effort"
            ]
            other = "medium" if effort != "medium" else "high"
            source = python_reviewer.read_text(encoding="utf-8")
            self.assertEqual(tomllib.loads(source)["model_reasoning_effort"], effort)
            python_reviewer.write_text(
                source.replace(
                    f'model_reasoning_effort = "{effort}"',
                    f'model_reasoning_effort = "{other}"',
                ),
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=profile-attribution:python_reviewer:"
                "runtime-view-divergence",
                result.stdout,
            )
            self.assertIn(
                f"CODEX_AGENT_ROLE_FINDING=model-settings:python_reviewer:expected-{effort}-reasoning",
                result.stdout,
            )

    def test_deprecated_codex_models_are_reported(self) -> None:
        """Deprecated Codex model slugs should stay out of role TOML."""
        with tempfile.TemporaryDirectory() as tmp_dir:
            root = Path(tmp_dir)
            copy_eval_root(root)
            worker = root / ".codex" / "agents" / "worker.toml"
            worker.write_text(
                worker.read_text(encoding="utf-8").replace(
                    f'model = "{expected_role_metadata()["worker"]["model"]}"',
                    'model = "gpt-5.3-codex"',
                ),
                encoding="utf-8",
            )

            result = run_eval("--root", str(root))

            self.assertEqual(result.returncode, 1)
            self.assertIn(
                "CODEX_AGENT_ROLE_FINDING=model-settings:worker:deprecated-model-gpt-5.3-codex",
                result.stdout,
            )


if __name__ == "__main__":
    unittest.main()
