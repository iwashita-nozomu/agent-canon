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
                "CODEX_AGENT_ROLE_FINDING=generated-view:agents_config:role-view-binding-set-mismatch",
                result.stdout,
            )
            self.assertNotIn("Traceback", result.stderr)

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
