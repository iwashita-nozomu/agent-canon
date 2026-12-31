"""Tests for Codex runtime summary export."""

# @dependency-start
# contract test
# responsibility Tests Codex runtime summary export into the AgentCanon log archive.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_runtime_summary.rs exports bounded Codex runtime summaries
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs resolves codex-runtime archive paths
# upstream design ../../documents/runtime/runtime-log-archive.md documents runtime log archive ownership
# @dependency-end

from __future__ import annotations

import json
import os
import sqlite3
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

PROJECT_ROOT = Path(__file__).resolve().parents[2]
NATIVE_CLI = (
    os.environ.get("AGENT_CANON_NATIVE_BIN")
    or os.environ.get("AGENT_CANON_CLI")
    or str(PROJECT_ROOT / "tools" / "bin" / "agent-canon")
)


def mounted_log_archive_root(_canon_root: Path) -> Path:
    return Path(os.environ["AGENT_CANON_RUNTIME_ROOT"]) / "archive" / "agent-canon-log"


def repo_log_key(source_root: Path) -> str:
    runtime = Path(os.environ["AGENT_CANON_RUNTIME_ROOT"])
    result = subprocess.run(
        [
            NATIVE_CLI,
            "runtime-log-archive-git",
            "--source-root",
            str(source_root),
            "--canon-root",
            str(PROJECT_ROOT),
            "--runtime-root",
            str(runtime),
            "repo-key",
        ],
        check=False,
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    prefix = "RUNTIME_LOG_ARCHIVE_REPO_KEY="
    return next(line[len(prefix):] for line in result.stdout.splitlines() if line.startswith(prefix))


def reported_path(result: subprocess.CompletedProcess[str], name: str) -> Path:
    prefix = f"{name}="
    value = next(line[len(prefix):] for line in result.stdout.splitlines() if line.startswith(prefix))
    return Path(value)


class ExportCodexRuntimeSummaryTest(unittest.TestCase):
    """Validate bounded Codex runtime summary export."""

    def setUp(self) -> None:
        self._runtime_temp = tempfile.TemporaryDirectory()
        self._previous_runtime = os.environ.get("AGENT_CANON_RUNTIME_ROOT")
        root = Path(self._runtime_temp.name)
        self.source = root / "project-é"
        self.canon = root / "agent-canon"
        self.source.mkdir()
        self.canon.mkdir()
        runtime = root / "runtime"
        runtime.mkdir()
        os.environ["AGENT_CANON_RUNTIME_ROOT"] = str(runtime)

    def tearDown(self) -> None:
        if self._previous_runtime is None:
            os.environ.pop("AGENT_CANON_RUNTIME_ROOT", None)
        else:
            os.environ["AGENT_CANON_RUNTIME_ROOT"] = self._previous_runtime
        self._runtime_temp.cleanup()

    def export(self, *args: str) -> subprocess.CompletedProcess[str]:
        result = subprocess.run(
            [NATIVE_CLI, "export-codex-runtime-summary", "--source-root",
             str(self.source), "--canon-root", str(self.canon), *args],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        return result

    def logs(self, history_thread: str, sqlite_thread: str) -> tuple[str, ...]:
        mounted_log_archive_root(self.canon).mkdir(parents=True)
        history = self.source.parent / "history.jsonl"
        sqlite_log = self.source.parent / "logs_2.sqlite"
        write_history(history, history_thread)
        write_sqlite(sqlite_log, sqlite_thread)
        return ("--history-jsonl", str(history), "--sqlite-log", str(sqlite_log),
                "--recent-days", "5")

    def test_exports_idempotent_summary_without_prompt_text(self) -> None:
        """Exporter should write one bounded JSONL summary per unique observation."""
        subprocess.run(["git", "init", "-q", str(self.source)], check=True)
        subprocess.run(
            ["git", "-C", str(self.source), "remote", "add", "origin",
             "https://github.com/example/runtime-summary-fixture.git"], check=True
        )
        thread_id = "019e64a8-041d-7080-a5d6-09fa11cc0435"
        args = (
            *self.logs(thread_id, thread_id),
            "--thread-id",
            thread_id,
            "--print-json",
        )
        first = self.export(*args)
        second = self.export(*args)
        records = read_jsonl(reported_path(first, "CODEX_RUNTIME_SUMMARY_OUTPUT"))
        index = read_jsonl(reported_path(first, "CODEX_RUNTIME_SUMMARY_INDEX"))
        printed, separator, _ = first.stdout.partition("CODEX_RUNTIME_SUMMARY=pass\n")

        self.assertIn("CODEX_RUNTIME_SUMMARY_STATUS=appended", first.stdout)
        self.assertIn("CODEX_RUNTIME_SUMMARY_INDEX_STATUS=appended", first.stdout)
        self.assertIn("CODEX_RUNTIME_SUMMARY_STATUS=already-present", second.stdout)
        self.assertIn(
            "CODEX_RUNTIME_SUMMARY_INDEX_STATUS=already-present", second.stdout
        )
        self.assertEqual(len(records), 1)
        self.assertEqual(len(index), 1)
        record = records[0]
        self.assertTrue(separator)
        self.assertEqual(json.loads(printed)["schema"], "codex-runtime-summary.v1")
        self.assertIn("\\u00e9", printed)
        self.assertNotIn("é", printed)
        self.assertEqual(record["schema"], "codex-runtime-summary.v1")
        for key in ("conversation_id", "session_id", "thread_id"):
            self.assertEqual(record[key], thread_id)
        self.assertEqual(record["source_repo_key"], repo_log_key(self.source))
        self.assertEqual(record["agent_canon_git_head"], "")
        self.assertEqual(record["history"]["entry_count"], 1)
        self.assertEqual(record["sqlite"]["row_count"], 3)
        self.assertEqual(record["tokens"]["live_turn_count"], 1)
        self.assertEqual(record["tokens"]["live_total_usage_tokens"], 123456)
        self.assertEqual(record["tokens"]["latest_estimated_token_count"], 110000)
        self.assertEqual(record["runtime"]["tool_call_counts"]["exec_command"], 1)
        self.assertNotIn("secret prompt text", json.dumps(record, sort_keys=True))
        self.assertEqual(index[0]["schema"], "codex-runtime-summary-index.v1")
        for key in ("conversation_id", "session_id", "thread_id"):
            self.assertEqual(index[0][key], thread_id)
        self.assertEqual(
            index[0]["summary_path"], f"chats/{thread_id}/summary-no-git-head.jsonl"
        )

    def test_all_threads_exports_discovered_history_and_sqlite_threads(self) -> None:
        """Bulk rescue should export every bounded thread discovered in runtime logs."""
        history_thread = "019e64a8-041d-7080-a5d6-09fa11cc0001"
        sqlite_thread = "019e64a8-041d-7080-a5d6-09fa11cc0002"
        result = self.export(*self.logs(history_thread, sqlite_thread), "--all-threads")
        index_path = reported_path(result, "CODEX_RUNTIME_SUMMARY_INDEX")
        exported = sorted(path.name for path in (index_path.parent / "chats").iterdir()
                          if path.is_dir())
        index_records = read_jsonl(index_path)

        self.assertIn("CODEX_RUNTIME_SUMMARY_THREADS=2", result.stdout)
        self.assertEqual(exported, [history_thread, sqlite_thread])
        self.assertEqual(len(index_records), 2)

    def test_missing_thread_id_skips_without_writing(self) -> None:
        """Hook callers can run exporter safely before CODEX_THREAD_ID exists."""
        result = self.export("--thread-id", "")
        self.assertIn("CODEX_RUNTIME_SUMMARY=skip", result.stdout)


def read_jsonl(path: Path) -> list[dict]:
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip()]


def write_history(path: Path, thread_id: str) -> None:
    """Write minimal Codex history without exporting prompt text."""
    path.write_text(
        json.dumps(
            {
                "session_id": thread_id,
                "ts": int(time.time()),
                "text": "secret prompt text",
            },
            separators=(",", ":"),
        )
        + "\n",
        encoding="utf-8",
    )


def write_sqlite(path: Path, thread_id: str) -> None:
    """Write a minimal Codex logs_2.sqlite fixture."""
    now = int(time.time())
    with sqlite3.connect(path) as connection:
        connection.execute(
            """
            CREATE TABLE logs (
                id INTEGER PRIMARY KEY,
                ts INTEGER NOT NULL,
                ts_nanos INTEGER NOT NULL,
                level TEXT NOT NULL,
                target TEXT NOT NULL,
                feedback_log_body TEXT,
                module_path TEXT,
                file TEXT,
                line INTEGER,
                thread_id TEXT,
                process_uuid TEXT,
                estimated_bytes INTEGER NOT NULL DEFAULT 0
            )
            """
        )
        rows = [
            (
                "INFO",
                "codex_core::session::turn",
                "post sampling token usage turn_id=turn-a "
                "total_usage_tokens=123456 estimated_token_count=110000 "
                "token_limit_reached=false model=gpt-5.5 "
                "codex.turn.reasoning_effort=xhigh",
                1200,
            ),
            (
                "INFO",
                "codex_core::stream_events_utils",
                "ToolCall: exec_command {'cmd': 'true'} turn.id=turn-a model=gpt-5.5",
                100,
            ),
            (
                "TRACE",
                "codex_api::endpoint::responses_websocket",
                "model=gpt-5.5 codex.turn.reasoning_effort=xhigh",
                50,
            ),
        ]
        for level, target, body, estimated_bytes in rows:
            connection.execute(
                """
                INSERT INTO logs (
                    ts, ts_nanos, level, target, feedback_log_body, thread_id, estimated_bytes
                ) VALUES (?, 0, ?, ?, ?, ?, ?)
                """,
                (now, level, target, body, thread_id, estimated_bytes),
            )


if __name__ == "__main__":
    unittest.main()
