"""Public native private feedback contracts; Python is only the test oracle."""

# @dependency-start
# contract test
# responsibility Verifies native private storage, body-free output and OS lock interoperability.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs native behavior
# upstream design ../../documents/runtime/private-feedback-knowledge.md storage contract
# @dependency-end

from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import time
from contextlib import contextmanager
from pathlib import Path
from typing import Iterator

import pytest

SCHEMA = "agent-canon.private-feedback-sync-request.v1"


@pytest.fixture(scope="session")
def native() -> str:
    """Use the selected built executable; never build or substitute the old adapter."""
    executable = os.environ.get("AGENT_CANON_NATIVE_BIN") or shutil.which("agent-canon")
    if not executable:
        raise RuntimeError(
            "Set AGENT_CANON_NATIVE_BIN to the candidate native executable"
        )
    return executable


@pytest.fixture(scope="session")
def content_native(native: str, tmp_path_factory: pytest.TempPathFactory) -> str:
    probe_root = tmp_path_factory.mktemp("private-content-provider")
    probe = invoke(
        native,
        probe_root / "runtime",
        "k",
        "search",
        "--content",
        "--query",
        "provider-probe",
        log_root=probe_root / "missing-log",
    )
    if probe.returncode == 2 and json.loads(probe.stderr).get("code") == (
        "content_search_unavailable"
    ):
        pytest.skip("candidate CLI was built without private-content-search")
    assert probe.returncode == 0, probe.stderr
    return native


def invoke(
    native: str,
    runtime: Path,
    *argv: str,
    log_root: Path | None = None,
    body: str | None = None,
    extra_env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    # Test configuration stays before a caller's literal-argument delimiter.
    args = [native, argv[0], "--runtime-root", str(runtime)]
    if log_root is not None:
        args.extend(["--log-root", str(log_root)])
    args.extend(argv[1:])
    return subprocess.run(
        args,
        input=body,
        text=True,
        capture_output=True,
        check=False,
        env={
            **os.environ,
            "AGENT_CANON_SOURCE_COMMIT": "a" * 40,
            "AGENT_CANON_PYTHON": str(runtime / "must-not-run-python"),
            **(extra_env or {}),
        },
    )


def metadata(result: subprocess.CompletedProcess[str]) -> dict[str, str]:
    assert result.returncode == 0, result.stderr
    assert result.stderr == ""
    return json.loads(result.stdout.splitlines()[0])


@pytest.mark.parametrize("literal", ["--help", "-h"])
def test_literal_help_after_delimiter_is_stored(
    native: str, tmp_path: Path, literal: str
) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(
        native, runtime, "k", "add", "literal-help", "--", literal, "sentinel"
    )
    meta = metadata(result)
    body = f"{literal} sentinel\n"
    record = runtime / "spool/private-feedback" / meta["locator"]
    assert record.read_text(encoding="utf-8").endswith(f"\n\n{body}")
    assert (
        meta["content_digest"] == "sha256:" + hashlib.sha256(body.encode()).hexdigest()
    )
    assert meta["status"] == "spooled"
    assert "sentinel" not in result.stdout + result.stderr
    assert (runtime / "spool/private-feedback/sync-request.json").is_file()


@pytest.mark.parametrize(
    "argv",
    [
        ("k", "add", "topic", "--run", "--help"),
        ("k", "search", "--query", "--help"),
        ("k", "unknown-operation", "--help"),
        ("k", "add", "topic", "--unknown"),
    ],
)
def test_parse_failure_before_help_is_not_success(
    native: str, tmp_path: Path, argv: tuple[str, ...]
) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(native, runtime, *argv)
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "usage"
    assert result.stdout == ""
    assert not runtime.exists()


@pytest.mark.parametrize(
    ("argv", "expected_code"),
    [
        (("k", "search", "--content"), "query_required"),
        (("k", "search", "--history"), "usage"),
        (("k", "search", "--compare"), "query_required"),
        (("k", "search", "--compare", "--content", "--query", "topic"), "usage"),
    ],
)
def test_content_search_requires_an_explicit_query_and_backend(
    native: str, tmp_path: Path, argv: tuple[str, ...], expected_code: str
) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(native, runtime, *argv)
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == expected_code
    assert result.stdout == ""
    assert not runtime.exists()


@pytest.mark.parametrize(
    "argv",
    [
        ("k", "--help"),
        ("k", "add", "--help"),
        ("k", "--unknown", "--help"),
        ("k", "add", "topic", "--unknown", "--help"),
        ("k", "add", "topic", "--help", "--unknown"),
    ],
)
def test_ordered_help_precedes_deferred_unknown_errors(
    native: str, tmp_path: Path, argv: tuple[str, ...]
) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(native, runtime, *argv)
    assert result.returncode == 0
    assert result.stderr == ""
    assert "Private AgentCanon feedback and knowledge" in result.stdout
    assert not runtime.exists()


def test_direct_text_and_stdin_write_metadata_only(native: str, tmp_path: Path) -> None:
    runtime = tmp_path / "runtime"
    direct = invoke(
        native,
        runtime,
        "k",
        "add",
        "topic",
        "direct prose",
        "--run",
        "r1",
        "--task",
        "t1",
    )
    via_stdin = invoke(
        native,
        runtime,
        "k",
        "add",
        "stdin-topic",
        "--stdin",
        "--run",
        "r2",
        "--task",
        "t2",
        body="stdin prose",
    )
    assert metadata(direct)["input_mode"] == "text"
    assert metadata(via_stdin)["input_mode"] == "stdin"
    assert "direct prose" not in direct.stdout + direct.stderr
    assert "stdin prose" not in via_stdin.stdout + via_stdin.stderr
    candidate = runtime / "spool/private-feedback/knowledge/topics/topic/candidate.md"
    assert candidate.read_text(encoding="utf-8").endswith("\n\ndirect prose\n")
    assert (
        runtime / "spool/private-feedback/knowledge/topics/stdin-topic/candidate.md"
    ).is_file()
    request = runtime / "spool/private-feedback/sync-request.json"
    payload = json.loads(request.read_text(encoding="utf-8"))
    assert set(payload) == {
        "execution_plane",
        "operation",
        "requested_at",
        "schema",
        "source_commit",
    }
    assert payload["schema"] == SCHEMA
    assert payload["source_commit"] == "a" * 40
    assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", payload["requested_at"])
    assert (
        request.read_text(encoding="utf-8")
        == json.dumps(payload, sort_keys=True, separators=(",", ":")) + "\n"
    )
    assert "direct prose" not in request.read_text(encoding="utf-8")


def test_k_and_f_sync_reuse_body_free_request(native: str, tmp_path: Path) -> None:
    runtime = tmp_path / "runtime"
    metadata(
        invoke(
            native,
            runtime,
            "k",
            "add",
            "knowledge",
            "private knowledge",
            "--task",
            "t1",
        )
    )
    request = runtime / "spool/private-feedback/sync-request.json"
    before = request.read_bytes()
    assert metadata(invoke(native, runtime, "k", "sync"))["request_reused"] == "yes"
    metadata(
        invoke(
            native, runtime, "f", "add", "feedback", "private feedback", "--task", "t1"
        )
    )
    assert metadata(invoke(native, runtime, "f", "sync"))["request_reused"] == "yes"
    assert request.read_bytes() == before
    assert b"private knowledge" not in before
    assert b"private feedback" not in before


@pytest.mark.parametrize(
    "body",
    [
        "token=do-not-store",
        "Bearer do-not-store",
        "APİ_KEY=do-not-store",
        "-----BEGIN OPENSSH KEY-----",
    ],
)
def test_redaction_precedes_persistence(native: str, tmp_path: Path, body: str) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(native, runtime, "f", "add", "secret-topic", "--stdin", body=body)
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "private_data_rejected"
    assert body not in result.stdout + result.stderr
    assert "do-not-store" not in result.stdout + result.stderr
    assert not runtime.exists()


@pytest.mark.parametrize("family", ["k", "knowledge", "f", "feedback"])
def test_capture_has_runtime_topic(native: str, tmp_path: Path, family: str) -> None:
    runtime = tmp_path / "runtime"
    result = invoke(
        native,
        runtime,
        family,
        "capture",
        "--stdin",
        body="source=user target=skill action=repair",
    )
    meta = metadata(result)
    assert meta["topic"] == "runtime-feedback"
    assert meta["kind"] == "feedback"
    assert meta["status"] == "spooled"
    assert (runtime / "spool/private-feedback" / meta["locator"]).is_file()


def test_structured_capture_preserves_monitor_metadata(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    body = "  source=user target=agent-log action=knowledge_record runtime_feedback=observed  "
    result = invoke(
        native,
        runtime,
        "f",
        "capture",
        "--structured-log",
        "--stdin",
        "--run",
        "run-1",
        body=body,
        extra_env={"AGENT_CANON_TASK_ID": "unrelated-task"},
    )
    meta = metadata(result)
    assert meta["input_mode"] == "structured-log"
    assert meta["status"] == "observed"
    assert meta["run"] == "run-1"
    assert meta["task"] == ""
    assert (
        meta["content_digest"]
        == "sha256:" + hashlib.sha256((body.strip() + "\n").encode()).hexdigest()
    )
    assert meta["sync_request"] == "created"
    stored = (runtime / "spool/private-feedback" / meta["locator"]).read_text(
        encoding="utf-8"
    )
    assert "input_mode: structured-log" in stored
    assert stored.endswith(body.strip() + "\n")
    assert body.strip() not in result.stdout + result.stderr
    assert (
        "runtime_feedback=observed"
        not in (runtime / "spool/private-feedback/sync-request.json").read_text()
    )


def test_capture_limit_is_utf8_bytes(native: str, tmp_path: Path) -> None:
    result = invoke(
        native,
        tmp_path / "runtime",
        "f",
        "capture",
        "--structured-log",
        "--stdin",
        body="あ" * 6000,
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "private_data_rejected"
    assert not (tmp_path / "runtime").exists()


def test_two_task_uses_promote_and_same_task_dedupes(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "missing-log"
    metadata(
        invoke(
            native,
            runtime,
            "k",
            "add",
            "promotion",
            "Keep the owner boundary",
            "--run",
            "r1",
            "--task",
            "t1",
        )
    )
    first = metadata(
        invoke(
            native,
            runtime,
            "k",
            "use",
            "promotion",
            "--run",
            "r1",
            "--task",
            "t1",
            log_root=log_root,
        )
    )
    duplicate = metadata(
        invoke(
            native,
            runtime,
            "k",
            "use",
            "promotion",
            "--run",
            "r1b",
            "--task",
            "t1",
            log_root=log_root,
        )
    )
    assert first["status"] == "used"
    assert duplicate["status"] == "duplicate"
    assert not (runtime / "private-skills/promotion/SKILL.md").exists()
    second = metadata(
        invoke(
            native,
            runtime,
            "k",
            "use",
            "promotion",
            "--run",
            "r2",
            "--task",
            "t2",
            log_root=log_root,
        )
    )
    assert second["promotion"] == "private-skill-candidate"
    skill = (runtime / "private-skills/promotion/SKILL.md").read_text(encoding="utf-8")
    assert "Keep the owner boundary" in skill
    assert "not public AgentCanon policy" in skill
    assert "- task:t1" in skill and "- task:t2" in skill
    assert (
        runtime / "spool/private-feedback/runtime/skills/promotion/SKILL.md"
    ).read_text(encoding="utf-8") == skill


def test_read_show_is_opt_in_and_search_hashes_file(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    metadata(invoke(native, runtime, "k", "add", "topic", "local body"))
    archived = log_root / "knowledge/topics/topic/candidate.md"
    archived.parent.mkdir(parents=True)
    archived.write_text("archived body\n", encoding="utf-8")
    read = invoke(
        native, runtime, "k", "read", "topic", "--task", "t1", log_root=log_root
    )
    assert metadata(read)["status"] == "present"
    assert "archived body" not in read.stdout
    assert not (
        runtime / "spool/private-feedback/knowledge/topics/topic/use-receipt.md"
    ).exists()
    assert not (runtime / "private-skills/topic/SKILL.md").exists()
    second_read = invoke(
        native, runtime, "k", "read", "topic", "--task", "t2", log_root=log_root
    )
    assert metadata(second_read)["status"] == "present"
    assert not (
        runtime / "spool/private-feedback/knowledge/topics/topic/use-receipt.md"
    ).exists()
    assert not (runtime / "private-skills/topic/SKILL.md").exists()
    shown = invoke(
        native,
        runtime,
        "k",
        "read",
        "topic",
        "--task",
        "t1",
        "--show",
        log_root=log_root,
    )
    assert shown.stdout.splitlines()[1:] == ["archived body"]
    result = invoke(
        native, runtime, "k", "search", "--query", "topic", log_root=log_root
    )
    assert result.returncode == 0, result.stderr
    records = json.loads(result.stdout)["results"]
    assert any(
        record["content_digest"]
        == "sha256:" + hashlib.sha256(archived.read_bytes()).hexdigest()
        for record in records
    )
    candidate_records = [
        record
        for record in records
        if record["locator"] == "knowledge/topics/topic/candidate.md"
    ]
    assert {record["storage"] for record in candidate_records} == {
        "pending",
        "archived",
    }
    assert "archived body" not in result.stdout
    body_search = invoke(
        native, runtime, "k", "search", "--query", "archived body", log_root=log_root
    )
    assert json.loads(body_search.stdout)["results"] == []


def test_explicit_memvid_content_search_stays_local_and_body_free(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    body = "Private sentence with the unique English lighthouse phrase and こんにちは indexing.\n"
    added = metadata(invoke(native, runtime, "k", "add", "topic", body.rstrip()))
    locator = added["locator"]
    candidate = runtime / "spool/private-feedback" / locator
    digest = "sha256:" + hashlib.sha256(candidate.read_bytes()).hexdigest()

    metadata_only = invoke(
        native,
        runtime,
        "k",
        "search",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert metadata_only.returncode == 0, metadata_only.stderr
    assert json.loads(metadata_only.stdout)["results"] == []

    index_directory = runtime / "private-feedback-search"
    assert not index_directory.exists()
    comparison = invoke(
        native,
        runtime,
        "k",
        "search",
        "--compare",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert comparison.returncode == 0, comparison.stderr
    comparison_payload = json.loads(comparison.stdout)
    assert comparison_payload["mode"] == "comparison"
    assert comparison_payload["baseline"]["result_count"] == 0
    assert comparison_payload["baseline"]["derived_index_storage_bytes"] == 0
    assert comparison_payload["baseline"]["latency_ms"] >= 0
    assert comparison_payload["content"]["total_hits"] == 1
    assert comparison_payload["content"]["raw_evidence"]["unique_record_count"] == 1
    assert comparison_payload["content"]["derived_pages"]["unique_page_count"] == 0
    assert comparison_payload["content"]["index_storage_bytes"] > 0
    assert comparison_payload["content"]["index_build_ms"] >= 0
    assert comparison_payload["content"]["query_elapsed_ms"] >= 0
    assert comparison_payload["content"]["wall_elapsed_ms"] >= 0
    assert comparison_payload["comparison"] == {
        "shared_records": 0,
        "metadata_only_records": 0,
        "content_only_records": 1,
        "raw_derived_shared_records": 0,
    }
    assert body not in comparison.stdout + comparison.stderr
    assert "lighthouse" not in comparison.stdout + comparison.stderr

    content = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert content.returncode == 0, content.stderr
    payload = json.loads(content.stdout)
    assert payload["backend"] == "memvid-core@2.0.140"
    assert payload["mode"] == "content"
    assert payload["history"] is False
    assert payload["results"] == [
        {
            "locator": locator,
            "content_digest": digest,
            "status": "indexed",
            "storage": ["pending"],
            "source_revision": digest,
            "source_time": "unavailable",
            "historical": False,
            "rank": 1,
        }
    ]
    assert body not in content.stdout + content.stderr
    assert "lighthouse" not in content.stdout + content.stderr
    index = index_directory / "private-feedback.mv2"
    assert index.is_file()
    assert comparison_payload["content"]["index_storage_bytes"] == index.stat().st_size
    assert not (index_directory / ".private-feedback.stage.mv2").exists()

    reopened = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "こんにちは",
        log_root=tmp_path / "offline-log-not-mounted",
    )
    assert reopened.returncode == 0, reopened.stderr
    assert json.loads(reopened.stdout)["results"][0]["locator"] == locator
    assert body not in reopened.stdout + reopened.stderr

    copied_runtime = tmp_path / "copied-runtime"
    (copied_runtime / "spool").mkdir(parents=True)
    shutil.copytree(
        runtime / "spool/private-feedback",
        copied_runtime / "spool/private-feedback",
    )
    shutil.copytree(
        runtime / "private-feedback-search",
        copied_runtime / "private-feedback-search",
    )
    copied = invoke(
        native,
        copied_runtime,
        "k",
        "search",
        "--content",
        "--query",
        "lighthouse",
        log_root=tmp_path / "copy-has-no-mounted-log",
    )
    assert copied.returncode == 0, copied.stderr
    assert json.loads(copied.stdout)["results"][0]["locator"] == locator
    assert body not in copied.stdout + copied.stderr

    direct_read = invoke(
        native,
        runtime,
        "k",
        "read",
        locator,
        "--task",
        "read-1",
        log_root=log_root,
    )
    assert metadata(direct_read)["locator"] == locator
    assert body not in direct_read.stdout + direct_read.stderr
    assert not (
        runtime / "spool/private-feedback/knowledge/topics/topic/use-receipt.md"
    ).exists()
    shown = invoke(
        native,
        runtime,
        "k",
        "read",
        locator,
        "--show",
        "--task",
        "read-1",
        log_root=log_root,
    )
    assert body.strip() in shown.stdout

    feedback_body = "feedback-only retrieval phrase"
    feedback_meta = metadata(
        invoke(native, runtime, "f", "add", "review", feedback_body)
    )
    feedback_search = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "retrieval",
        log_root=log_root,
    )
    feedback_hit = next(
        item
        for item in json.loads(feedback_search.stdout)["results"]
        if item["locator"] == feedback_meta["locator"]
    )
    feedback_record = runtime / "spool/private-feedback" / feedback_meta["locator"]
    assert (
        feedback_hit["content_digest"]
        == "sha256:" + hashlib.sha256(feedback_record.read_bytes()).hexdigest()
    )
    feedback_read = invoke(
        native,
        runtime,
        "k",
        "read",
        feedback_meta["locator"],
        "--task",
        "read-feedback",
        log_root=log_root,
    )
    assert metadata(feedback_read)["kind"] == "feedback-record-metadata"
    assert feedback_body not in feedback_read.stdout
    feedback_shown = invoke(
        native,
        runtime,
        "k",
        "read",
        feedback_meta["locator"],
        "--show",
        "--task",
        "read-feedback",
        log_root=log_root,
    )
    assert feedback_shown.stdout.splitlines()[1:] == [feedback_body]


def test_memvid_index_deduplicates_sources_tracks_revisions_and_separates_history(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    metadata(invoke(native, runtime, "k", "add", "topic", "old revision lighthouse"))
    locator = "knowledge/topics/topic/candidate.md"
    pending = runtime / "spool/private-feedback" / locator
    archived = log_root / locator
    archived.parent.mkdir(parents=True)
    archived.write_bytes(pending.read_bytes())

    first = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert first.returncode == 0, first.stderr
    first_payload = json.loads(first.stdout)
    first_record = next(
        item for item in first_payload["results"] if item["locator"] == locator
    )
    assert first_record["storage"] == ["archived", "pending"]
    assert (
        len([item for item in first_payload["results"] if item["locator"] == locator])
        == 1
    )
    old_digest = first_record["content_digest"]
    index = runtime / "private-feedback-search/private-feedback.mv2"
    first_frames = first_payload["index_frames"]

    # Fixture mutation represents an authorized source revision delivered by the host owner.
    revised = pending.read_text(encoding="utf-8").replace(
        "old revision lighthouse", "new revision seaglass"
    )
    pending.write_text(revised, encoding="utf-8")
    archived.write_text(revised, encoding="utf-8")
    updated = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "seaglass",
        log_root=log_root,
    )
    assert updated.returncode == 0, updated.stderr
    updated_payload = json.loads(updated.stdout)
    current = next(
        item for item in updated_payload["results"] if item["locator"] == locator
    )
    assert current["content_digest"] != old_digest
    assert current["historical"] is False
    assert updated_payload["index_frames"] > first_frames

    stale = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert stale.returncode == 0, stale.stderr
    assert all(
        item["locator"] != locator for item in json.loads(stale.stdout)["results"]
    )

    historical = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--history",
        "--query",
        "lighthouse",
        log_root=log_root,
    )
    assert historical.returncode == 0, historical.stderr
    history_rows = json.loads(historical.stdout)["results"]
    assert len([item for item in history_rows if item["locator"] == locator]) == 1
    assert next(item for item in history_rows if item["locator"] == locator)[
        "historical"
    ]

    # Same source snapshot is idempotent: the current frame is not reinserted.
    repeated = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "seaglass",
        log_root=log_root,
    )
    assert repeated.returncode == 0, repeated.stderr
    assert (
        json.loads(repeated.stdout)["index_frames"] == updated_payload["index_frames"]
    )

    pending.unlink()
    archived.unlink()
    removed = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "seaglass",
        log_root=log_root,
    )
    assert removed.returncode == 0, removed.stderr
    assert all(
        item["locator"] != locator for item in json.loads(removed.stdout)["results"]
    )
    removed_history = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--history",
        "--query",
        "seaglass",
        log_root=log_root,
    )
    assert removed_history.returncode == 0, removed_history.stderr
    assert any(
        item["locator"] == locator
        for item in json.loads(removed_history.stdout)["results"]
    )


def test_memvid_wal_growth_reopens_and_leaves_no_staging_sidecar(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime = tmp_path / "runtime"
    body = ("ordinary fixture words " * 7000) + "walmarker sentinel phrase\n"
    added = metadata(
        invoke(native, runtime, "k", "add", "large-fixture", "--stdin", body=body)
    )
    first = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "walmarker",
        log_root=tmp_path / "private-log",
    )
    assert first.returncode == 0, first.stderr
    first_payload = json.loads(first.stdout)
    assert first_payload["results"][0]["locator"] == added["locator"]
    index_directory = runtime / "private-feedback-search"
    index = index_directory / "private-feedback.mv2"
    assert index.stat().st_size > 64 * 1024
    # The pinned MV2 header stores the little-endian embedded WAL size at [24, 32).
    wal_size = int.from_bytes(index.read_bytes()[24:32], "little")
    assert wal_size > 64 * 1024
    first_frames = first_payload["index_frames"]
    assert first_payload["index_bytes"] > 64 * 1024

    reopened = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "walmarker",
        log_root=tmp_path / "private-log",
    )
    assert reopened.returncode == 0, reopened.stderr
    reopened_payload = json.loads(reopened.stdout)
    assert reopened_payload["results"][0]["locator"] == added["locator"]
    assert reopened_payload["index_frames"] == first_frames
    assert reopened_payload["index_bytes"] == index.stat().st_size
    assert reopened_payload["index_bytes"] > 64 * 1024
    assert {path.name for path in index_directory.iterdir()} == {index.name}


def test_memvid_hit_carries_archived_source_revision_and_time(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    meta = metadata(invoke(native, runtime, "k", "add", "topic", "source anchor"))
    locator = meta["locator"]
    archived = log_root / locator
    archived.parent.mkdir(parents=True)
    archived.write_bytes((runtime / "spool/private-feedback" / locator).read_bytes())
    subprocess.run(["git", "-C", str(log_root), "init", "-q"], check=True)
    subprocess.run(
        ["git", "-C", str(log_root), "config", "user.name", "Fixture"], check=True
    )
    subprocess.run(
        ["git", "-C", str(log_root), "config", "user.email", "fixture@example.invalid"],
        check=True,
    )
    environment = {
        **os.environ,
        "GIT_AUTHOR_DATE": "2026-10-01T00:00:00+00:00",
        "GIT_COMMITTER_DATE": "2026-10-01T00:00:00+00:00",
    }
    subprocess.run(
        ["git", "-C", str(log_root), "add", "--", locator],
        check=True,
        env=environment,
    )
    subprocess.run(
        ["git", "-C", str(log_root), "commit", "-q", "-m", "fixture source"],
        check=True,
        env=environment,
    )
    revision = subprocess.check_output(
        ["git", "-C", str(log_root), "rev-parse", "HEAD"], text=True
    ).strip()
    timestamp = subprocess.check_output(
        ["git", "-C", str(log_root), "show", "-s", "--format=%cI", "HEAD"],
        text=True,
    ).strip()

    result = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "anchor",
        log_root=log_root,
    )
    assert result.returncode == 0, result.stderr
    hit = json.loads(result.stdout)["results"][0]
    assert hit["source_revision"] == revision
    assert hit["source_time"] == timestamp


def test_private_wiki_revisions_track_sources_and_hide_stale_pages(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    source_a = metadata(
        invoke(
            native, runtime, "k", "add", "source-a", "original lighthouse observation"
        )
    )
    source_a_path = runtime / "spool/private-feedback" / source_a["locator"]
    source_a_digest = "sha256:" + hashlib.sha256(source_a_path.read_bytes()).hexdigest()
    initial_draft = {
        "schema": "agent-canon.private-wiki-page.v1",
        "title": "Lighthouse concept",
        "scope": "private fixture synthesis",
        "claims": [
            {
                "id": "claim-1",
                "text": "Original synthesis statement.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": source_a_digest,
                        "span": "original lighthouse observation",
                    }
                ],
            }
        ],
        "related_pages": [],
        "open_questions": [],
    }
    created = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "lighthouse-concept",
        "--allow-source",
        f"{source_a['locator']}={source_a_digest}",
        "--stdin",
        body=json.dumps(initial_draft),
        log_root=log_root,
    )
    assert created.returncode == 0, created.stderr
    first_page = json.loads(created.stdout)
    assert first_page["status"] == "created"
    page_locator = "knowledge/wiki/lighthouse-concept/current.json"

    read_metadata = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "lighthouse-concept",
        log_root=log_root,
    )
    assert read_metadata.returncode == 0, read_metadata.stderr
    assert "content" not in json.loads(read_metadata.stdout)
    shown = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "lighthouse-concept",
        "--show",
        log_root=log_root,
    )
    assert json.loads(shown.stdout)["content"]["claims"][0]["text"] == (
        "Original synthesis statement."
    )

    old_search = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "Original synthesis",
        log_root=log_root,
    )
    assert page_locator in [
        row["locator"] for row in json.loads(old_search.stdout)["results"]
    ]

    source_b = metadata(
        invoke(
            native,
            runtime,
            "k",
            "add",
            "source-b",
            "--supersedes",
            f"{source_a['locator']}={source_a_digest}",
            "--stdin",
            body="corrected lighthouse observation",
            log_root=log_root,
        )
    )
    source_b_path = runtime / "spool/private-feedback" / source_b["locator"]
    source_b_digest = "sha256:" + hashlib.sha256(source_b_path.read_bytes()).hexdigest()

    stale = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "lint",
        "lighthouse-concept",
        log_root=log_root,
    )
    assert stale.returncode == 0, stale.stderr
    stale_payload = json.loads(stale.stdout)
    assert stale_payload["status"] == "stale"
    assert stale_payload["pages"][0]["stale_sources"] == [
        f"{source_a['locator']}={source_a_digest}"
    ]
    stale_search = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "Original synthesis",
        log_root=log_root,
    )
    assert page_locator not in [
        row["locator"] for row in json.loads(stale_search.stdout)["results"]
    ]

    revised_draft = {
        **initial_draft,
        "claims": [
            {
                "id": "claim-1",
                "text": "Revised synthesis statement.",
                "sources": [
                    {
                        "locator": source_b["locator"],
                        "content_digest": source_b_digest,
                        "span": "corrected lighthouse observation",
                    }
                ],
            }
        ],
    }
    revised = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "lighthouse-concept",
        "--allow-source",
        f"{source_b['locator']}={source_b_digest}",
        "--base-revision",
        first_page["revision"],
        "--stdin",
        body=json.dumps(revised_draft),
        log_root=log_root,
    )
    assert revised.returncode == 0, revised.stderr
    second_page = json.loads(revised.stdout)
    assert second_page["status"] == "updated"
    assert second_page["created_at"] != first_page["created_at"]
    conflict = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "lighthouse-concept",
        "--allow-source",
        f"{source_b['locator']}={source_b_digest}",
        "--base-revision",
        first_page["revision"],
        "--stdin",
        body=json.dumps(revised_draft),
        log_root=log_root,
    )
    assert conflict.returncode == 2
    assert json.loads(conflict.stderr)["code"] == "wiki_revision_conflict"

    old_revision = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "lighthouse-concept",
        "--revision",
        first_page["revision"],
        "--show",
        log_root=log_root,
    )
    assert old_revision.returncode == 0, old_revision.stderr
    old_payload = json.loads(old_revision.stdout)
    assert old_payload["historical"] is True
    assert old_payload["content"]["claims"][0]["text"] == (
        "Original synthesis statement."
    )
    as_of = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "lighthouse-concept",
        "--as-of",
        first_page["created_at"],
        "--show",
        log_root=log_root,
    )
    assert as_of.returncode == 0, as_of.stderr
    as_of_payload = json.loads(as_of.stdout)
    assert as_of_payload["historical"] is True
    assert as_of_payload["revision"] == first_page["revision"]
    current_lint = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "lint",
        log_root=log_root,
    )
    assert json.loads(current_lint.stdout)["status"] == "current"

    retraction = invoke(
        native,
        runtime,
        "f",
        "add",
        "withdrawal",
        "--retracts",
        f"{source_b['locator']}={source_b_digest}",
        "--stdin",
        body="source withdrawn by owner",
        log_root=log_root,
    )
    assert retraction.returncode == 0, retraction.stderr
    retracted_page = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "lint",
        "lighthouse-concept",
        log_root=log_root,
    )
    assert json.loads(retracted_page.stdout)["status"] == "stale"


def test_raw_and_derived_search_comparison_tracks_scope_corrections_and_sources(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    measurements: list[dict[str, object]] = []

    def add_source(
        topic: str, body: str, supersedes: str | None = None
    ) -> tuple[dict[str, str], str]:
        args = ["k", "add", topic]
        if supersedes is not None:
            args.extend(["--supersedes", supersedes])
        args.append("--stdin")
        result = metadata(invoke(native, runtime, *args, body=body, log_root=log_root))
        path = runtime / "spool/private-feedback" / result["locator"]
        return result, "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()

    def compare(label: str, query: str) -> dict[str, object]:
        result = invoke(
            native,
            runtime,
            "k",
            "search",
            "--compare",
            "--query",
            query,
            log_root=log_root,
        )
        assert result.returncode == 0, result.stderr
        assert "crossscopegamma" not in result.stdout + result.stderr
        payload = json.loads(result.stdout)
        assert payload["mode"] == "comparison"
        assert payload["query_fingerprint"].startswith("sha256:")
        measurements.append(
            {
                "case": label,
                "query_fingerprint": payload["query_fingerprint"],
                "baseline": payload["baseline"],
                "content": {
                    "total_hits": payload["content"]["total_hits"],
                    "raw_evidence": payload["content"]["raw_evidence"],
                    "derived_pages": payload["content"]["derived_pages"],
                    "index_storage_bytes": payload["content"]["index_storage_bytes"],
                    "index_frames": payload["content"]["index_frames"],
                    "index_build_ms": payload["content"]["index_build_ms"],
                    "query_elapsed_ms": payload["content"]["query_elapsed_ms"],
                    "wall_elapsed_ms": payload["content"]["wall_elapsed_ms"],
                    "wall_elapsed_us": payload["content"]["wall_elapsed_us"],
                },
                "comparison": payload["comparison"],
            }
        )
        return payload

    source_a, digest_a = add_source(
        "raw-a",
        "Scope fleet-alpha. Original threshold is seventy. Legacy marker is obsoleteomega.\n",
    )
    source_d, digest_d = add_source(
        "raw-d",
        "Scope fleet-alpha. Sensor B reads five psi above sensor A.\n",
    )
    source_c, _ = add_source(
        "raw-c",
        "Scope fleet-beta. Isolated deployment marker is crossscopegamma.\n",
    )

    initial_draft = {
        "schema": "agent-canon.private-wiki-page.v1",
        "title": "Fleet alpha threshold comparison",
        "scope": "fleet-alpha",
        "claims": [
            {
                "id": "threshold",
                "text": "The fleet-alpha baseline uses the obsoleteomega threshold.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": digest_a,
                        "span": "Legacy marker is obsoleteomega.",
                    }
                ],
            },
            {
                "id": "sensor-offset",
                "text": "Sensor B reads five psi above sensor A.",
                "sources": [
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    }
                ],
            },
            {
                "id": "comparison",
                "text": "The threshold and sensor offset are separate measures.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": digest_a,
                        "span": "Original threshold is seventy.",
                    },
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    },
                ],
            },
        ],
        "related_pages": [],
        "open_questions": [],
    }
    initial_write = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "fleet-alpha-comparison",
        "--allow-source",
        f"{source_a['locator']}={digest_a}",
        "--allow-source",
        f"{source_d['locator']}={digest_d}",
        "--stdin",
        body=json.dumps(initial_draft),
        log_root=log_root,
    )
    assert initial_write.returncode == 0, initial_write.stderr
    initial_revision = json.loads(initial_write.stdout)

    initial_threshold = compare("initial-current", "obsoleteomega")
    raw_initial = initial_threshold["content"]["raw_evidence"]["results"]
    derived_initial = initial_threshold["content"]["derived_pages"]["results"]
    assert [item["locator"] for item in raw_initial] == [source_a["locator"]]
    assert [item["locator"] for item in derived_initial] == [
        "knowledge/wiki/fleet-alpha-comparison/current.json"
    ]
    assert raw_initial[0]["storage"] == ["pending"]
    assert initial_threshold["baseline"]["derived_index_storage_bytes"] == 0

    multi_source = compare("multi-source-comparison", "five psi")
    assert [
        item["locator"] for item in multi_source["content"]["raw_evidence"]["results"]
    ] == [source_d["locator"]]
    assert len(multi_source["content"]["derived_pages"]["results"]) == 1

    raw_read = invoke(
        native,
        runtime,
        "k",
        "read",
        source_a["locator"],
        log_root=log_root,
    )
    assert metadata(raw_read)["locator"] == source_a["locator"]
    assert "obsoleteomega" not in raw_read.stdout
    raw_shown = invoke(
        native,
        runtime,
        "k",
        "read",
        source_a["locator"],
        "--show",
        log_root=log_root,
    )
    assert "obsoleteomega" in raw_shown.stdout

    source_b, digest_b = add_source(
        "raw-b",
        "Scope fleet-alpha. Correction: current threshold is seventy-four from 2026-02-01. Current marker is correctedtheta.\n",
        f"{source_a['locator']}={digest_a}",
    )
    stale_page = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "lint",
        "fleet-alpha-comparison",
        log_root=log_root,
    )
    assert json.loads(stale_page.stdout)["status"] == "stale"
    after_correction = compare("corrected-current-before-revision", "obsoleteomega")
    assert after_correction["content"]["raw_evidence"]["results"] == []
    assert after_correction["content"]["derived_pages"]["results"] == []

    history = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--history",
        "--query",
        "obsoleteomega",
        log_root=log_root,
    )
    assert history.returncode == 0, history.stderr
    history_locators = {
        item["locator"] for item in json.loads(history.stdout)["results"]
    }
    assert source_a["locator"] in history_locators
    assert "knowledge/wiki/fleet-alpha-comparison/current.json" in history_locators

    corrected_draft = {
        **initial_draft,
        "claims": [
            {
                "id": "threshold",
                "text": "The current fleet-alpha threshold uses correctedtheta.",
                "sources": [
                    {
                        "locator": source_b["locator"],
                        "content_digest": digest_b,
                        "span": "Current marker is correctedtheta.",
                    }
                ],
            },
            initial_draft["claims"][1],
            {
                "id": "comparison",
                "text": "The corrected threshold and sensor offset are separate measures.",
                "sources": [
                    {
                        "locator": source_b["locator"],
                        "content_digest": digest_b,
                        "span": "current threshold is seventy-four from 2026-02-01",
                    },
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    },
                ],
            },
        ],
    }
    revised = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "fleet-alpha-comparison",
        "--allow-source",
        f"{source_b['locator']}={digest_b}",
        "--allow-source",
        f"{source_d['locator']}={digest_d}",
        "--base-revision",
        initial_revision["revision"],
        "--stdin",
        body=json.dumps(corrected_draft),
        log_root=log_root,
    )
    assert revised.returncode == 0, revised.stderr
    corrected_read = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-comparison",
        "--show",
        log_root=log_root,
    )
    assert json.loads(corrected_read.stdout)["status"] == "current"
    assert "crossscopegamma" not in corrected_read.stdout
    assert "obsoleteomega" not in corrected_read.stdout

    corrected = compare("corrected-current", "correctedtheta")
    assert [
        item["locator"] for item in corrected["content"]["raw_evidence"]["results"]
    ] == [source_b["locator"]]
    assert [
        item["locator"] for item in corrected["content"]["derived_pages"]["results"]
    ] == ["knowledge/wiki/fleet-alpha-comparison/current.json"]

    cross_scope = compare("cross-scope-candidate", "crossscopegamma")
    assert [
        item["locator"] for item in cross_scope["content"]["raw_evidence"]["results"]
    ] == [source_c["locator"]]
    assert cross_scope["content"]["derived_pages"]["results"] == []
    corrected_as_of = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-comparison",
        "--as-of",
        initial_revision["created_at"],
        "--show",
        log_root=log_root,
    )
    as_of_payload = json.loads(corrected_as_of.stdout)
    assert as_of_payload["historical"] is True
    assert as_of_payload["revision"] == initial_revision["revision"]
    assert as_of_payload["status"] == "stale"

    missing_locator = "feedback/missing/0123456789abcdef.md"
    missing_read = invoke(
        native, runtime, "k", "read", missing_locator, log_root=log_root
    )
    assert missing_read.returncode == 2
    assert json.loads(missing_read.stderr)["code"] == "knowledge_not_found"
    missing_draft = {
        **corrected_draft,
        "claims": [
            {
                "id": "missing",
                "text": "A source whose bytes are absent cannot support this claim.",
                "sources": [
                    {
                        "locator": missing_locator,
                        "content_digest": "sha256:" + "0" * 64,
                        "span": "unavailable span",
                    }
                ],
            }
        ],
    }
    missing_page = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "missing-bytes",
        "--allow-source",
        f"{missing_locator}={'sha256:' + '0' * 64}",
        "--stdin",
        body=json.dumps(missing_draft),
        log_root=log_root,
    )
    assert missing_page.returncode == 2
    assert json.loads(missing_page.stderr)["code"] == "knowledge_not_found"
    assert not (
        runtime / "spool/private-feedback/knowledge/wiki/missing-bytes/current.json"
    ).exists()

    if os.name == "posix":
        spool = runtime / "spool/private-feedback"
        index_directory = runtime / "private-feedback-search"
        page_path = spool / "knowledge/wiki/fleet-alpha-comparison/current.json"
        assert spool.stat().st_mode & 0o077 == 0
        assert index_directory.stat().st_mode & 0o077 == 0
        assert page_path.stat().st_mode & 0o077 == 0
    assert not log_root.exists()

    source_root = Path(__file__).resolve().parents[2]
    source_commit = subprocess.check_output(
        ["git", "-C", str(source_root), "rev-parse", "HEAD"], text=True
    ).strip()
    artifact = {
        "schema": "agent-canon.private-memory-comparison.v1",
        "run_id": str(time.time_ns()),
        "source_commit": source_commit,
        "fixture": "synthetic fleet-alpha/fleet-beta private-feedback records and source-linked wiki page",
        "private_corpus_used": False,
        "remote_log_present": False,
        "comparisons": measurements,
        "checks": {
            "correction_removed_from_current": True,
            "old_version_available_in_history": True,
            "as_of_retrieved_initial_revision": True,
            "cross_scope_source_absent_from_derived_page": True,
            "missing_bytes_rejected": True,
            "source_locator_readback_available": True,
            "runtime_directories_private": os.name != "posix"
            or all(
                path.stat().st_mode & 0o077 == 0
                for path in [
                    runtime / "spool/private-feedback",
                    runtime / "private-feedback-search",
                    runtime
                    / "spool/private-feedback/knowledge/wiki/fleet-alpha-comparison/current.json",
                ]
            ),
        },
    }
    artifact_path = tmp_path / "raw-derived-comparison.json"
    artifact_bytes = json.dumps(artifact, indent=2, sort_keys=True).encode() + b"\n"
    artifact_path.write_bytes(artifact_bytes)
    assert json.loads(artifact_path.read_bytes()) == artifact


def test_private_raw_vs_derived_fixture_records_correction_scope_asof_and_missing_bytes(
    content_native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    measurements: list[dict[str, object]] = []

    def add_source(
        topic: str, body: str, supersedes: str | None = None
    ) -> tuple[dict[str, str], str]:
        args = ["k", "add", topic]
        if supersedes is not None:
            args.extend(["--supersedes", supersedes])
        args.append("--stdin")
        receipt = metadata(
            invoke(content_native, runtime, *args, body=body, log_root=log_root)
        )
        record_path = runtime / "spool/private-feedback" / receipt["locator"]
        record_digest = "sha256:" + hashlib.sha256(record_path.read_bytes()).hexdigest()
        return receipt, record_digest

    def draft(claims: list[dict[str, object]]) -> dict[str, object]:
        return {
            "schema": "agent-canon.private-wiki-page.v1",
            "title": "Fleet alpha threshold comparison",
            "scope": "fleet-alpha",
            "claims": claims,
            "related_pages": [],
            "open_questions": [],
        }

    def revise(
        body: dict[str, object],
        allow_sources: list[str],
        base_revision: str | None = None,
    ):
        args = ["k", "wiki", "revise", "fleet-alpha-comparison"]
        for source in allow_sources:
            args.extend(["--allow-source", source])
        if base_revision is not None:
            args.extend(["--base-revision", base_revision])
        args.append("--stdin")
        return invoke(
            content_native,
            runtime,
            *args,
            body=json.dumps(body),
            log_root=log_root,
        )

    def compare(label: str, query: str) -> dict[str, object]:
        result = invoke(
            content_native,
            runtime,
            "k",
            "search",
            "--compare",
            "--query",
            query,
            log_root=log_root,
        )
        assert result.returncode == 0, result.stderr
        assert query not in result.stdout + result.stderr
        payload = json.loads(result.stdout)
        measurements.append(
            {
                "case": label,
                "query_fingerprint": payload["query_fingerprint"],
                "baseline": payload["baseline"],
                "content": payload["content"],
                "comparison": payload["comparison"],
            }
        )
        return payload

    source_a, digest_a = add_source(
        "raw-a",
        "Scope fleet-alpha. Original threshold is seventy. Legacy marker is obsoleteomega.\n",
    )
    source_d, digest_d = add_source(
        "raw-d",
        "Scope fleet-alpha. Sensor B reads five psi above sensor A.\n",
    )
    source_c, _ = add_source(
        "raw-c",
        "Scope fleet-beta. Isolated deployment marker is crossscopegamma.\n",
    )
    initial_draft = draft(
        [
            {
                "id": "threshold",
                "text": "The fleet-alpha baseline uses the obsoleteomega threshold.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": digest_a,
                        "span": "Legacy marker is obsoleteomega.",
                    }
                ],
            },
            {
                "id": "sensor-offset",
                "text": "Sensor B reads five psi above sensor A.",
                "sources": [
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    }
                ],
            },
            {
                "id": "comparison",
                "text": "The threshold and sensor offset are separate measures.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": digest_a,
                        "span": "Original threshold is seventy.",
                    },
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    },
                ],
            },
        ]
    )
    neighbor_draft = draft(
        [
            {
                "id": "neighbor-sensor-offset",
                "text": "Sensor B reads five psi above sensor A.",
                "sources": [
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    }
                ],
            }
        ]
    )
    neighbor_draft["title"] = "Fleet alpha sensor note"
    neighbor_written = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "revise",
        "fleet-alpha-sensor-note",
        "--allow-source",
        f"{source_d['locator']}={digest_d}",
        "--stdin",
        body=json.dumps(neighbor_draft),
        log_root=log_root,
    )
    assert neighbor_written.returncode == 0, neighbor_written.stderr
    neighbor_revision = json.loads(neighbor_written.stdout)["revision"]
    neighbor_path = (
        runtime
        / "spool/private-feedback/knowledge/wiki/fleet-alpha-sensor-note/current.json"
    )
    neighbor_bytes_before = neighbor_path.read_bytes()
    initial_draft["related_pages"] = ["fleet-alpha-sensor-note"]
    created = revise(
        initial_draft,
        [f"{source_a['locator']}={digest_a}", f"{source_d['locator']}={digest_d}"],
    )
    assert created.returncode == 0, created.stderr
    initial_revision = json.loads(created.stdout)
    page_locator = "knowledge/wiki/fleet-alpha-comparison/current.json"
    cross_scope_draft = draft(
        [
            {
                "id": "out-of-scope",
                "text": "A fleet-alpha claim cannot cite fleet-beta material.",
                "sources": [
                    {
                        "locator": source_c["locator"],
                        "content_digest": "sha256:"
                        + hashlib.sha256(
                            (
                                runtime / "spool/private-feedback" / source_c["locator"]
                            ).read_bytes()
                        ).hexdigest(),
                        "span": "crossscopegamma",
                    }
                ],
            }
        ]
    )
    rejected_cross_scope = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "revise",
        "scope-violation",
        "--allow-source",
        f"{source_a['locator']}={digest_a}",
        "--allow-source",
        f"{source_d['locator']}={digest_d}",
        "--stdin",
        body=json.dumps(cross_scope_draft),
        log_root=log_root,
    )
    assert rejected_cross_scope.returncode == 2
    assert json.loads(rejected_cross_scope.stderr)["code"] == "wiki_source_not_allowed"
    assert not (
        runtime / "spool/private-feedback/knowledge/wiki/scope-violation/current.json"
    ).exists()

    initial = compare("raw-and-derived-before-correction", "obsoleteomega")
    assert [
        item["locator"] for item in initial["content"]["raw_evidence"]["results"]
    ] == [source_a["locator"]]
    assert [
        item["locator"] for item in initial["content"]["derived_pages"]["results"]
    ] == [page_locator]
    assert initial["content"]["raw_evidence"]["results"][0]["storage"] == ["pending"]
    assert initial["baseline"]["result_count"] == 0

    multi_source = compare("multi-record-comparison", "five psi")
    assert [
        item["locator"] for item in multi_source["content"]["raw_evidence"]["results"]
    ] == [source_d["locator"]]
    assert {
        item["locator"] for item in multi_source["content"]["derived_pages"]["results"]
    } == {page_locator, "knowledge/wiki/fleet-alpha-sensor-note/current.json"}

    direct_read = invoke(
        content_native, runtime, "k", "read", source_a["locator"], log_root=log_root
    )
    assert metadata(direct_read)["locator"] == source_a["locator"]
    assert "obsoleteomega" not in direct_read.stdout
    shown = invoke(
        content_native,
        runtime,
        "k",
        "read",
        source_a["locator"],
        "--show",
        log_root=log_root,
    )
    assert "obsoleteomega" in shown.stdout
    page_metadata = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-comparison",
        log_root=log_root,
    )
    assert "obsoleteomega" not in page_metadata.stdout

    source_b, digest_b = add_source(
        "raw-b",
        "Scope fleet-alpha. Correction: current threshold is seventy-four from 2026-02-01. Current marker is correctedtheta.\n",
        f"{source_a['locator']}={digest_a}",
    )
    contradictory_draft = draft(
        [
            {
                "id": "contradictory-threshold",
                "text": "The threshold is both seventy and seventy-four.",
                "sources": [
                    {
                        "locator": source_a["locator"],
                        "content_digest": digest_a,
                        "span": "Original threshold is seventy.",
                    },
                    {
                        "locator": source_b["locator"],
                        "content_digest": digest_b,
                        "span": "Current marker is correctedtheta.",
                    },
                ],
            }
        ]
    )
    contradictory = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "revise",
        "contradictory-page",
        "--allow-source",
        f"{source_a['locator']}={digest_a}",
        "--allow-source",
        f"{source_b['locator']}={digest_b}",
        "--stdin",
        body=json.dumps(contradictory_draft),
        log_root=log_root,
    )
    assert contradictory.returncode == 2
    assert json.loads(contradictory.stderr)["code"] == "wiki_source_not_current"
    stale = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "lint",
        "fleet-alpha-comparison",
        log_root=log_root,
    )
    assert json.loads(stale.stdout)["status"] == "stale"
    all_pages = invoke(content_native, runtime, "k", "wiki", "lint", log_root=log_root)
    all_page_rows = {
        item["page"]: item for item in json.loads(all_pages.stdout)["pages"]
    }
    assert all_page_rows["fleet-alpha-comparison"]["status"] == "stale"
    assert all_page_rows["fleet-alpha-sensor-note"]["status"] == "current"
    assert neighbor_path.read_bytes() == neighbor_bytes_before
    old_current = compare("old-fact-after-correction", "obsoleteomega")
    assert old_current["content"]["raw_evidence"]["results"] == []
    assert old_current["content"]["derived_pages"]["results"] == []
    old_history = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--history",
        "--query",
        "obsoleteomega",
        log_root=log_root,
    )
    assert old_history.returncode == 0, old_history.stderr
    old_history_locators = {
        item["locator"] for item in json.loads(old_history.stdout)["results"]
    }
    assert source_a["locator"] in old_history_locators
    assert page_locator in old_history_locators

    corrected_draft = draft(
        [
            {
                "id": "threshold",
                "text": "The current fleet-alpha threshold uses correctedtheta.",
                "sources": [
                    {
                        "locator": source_b["locator"],
                        "content_digest": digest_b,
                        "span": "Current marker is correctedtheta.",
                    }
                ],
            },
            initial_draft["claims"][1],
            {
                "id": "comparison",
                "text": "The corrected threshold and sensor offset are separate measures.",
                "sources": [
                    {
                        "locator": source_b["locator"],
                        "content_digest": digest_b,
                        "span": "current threshold is seventy-four from 2026-02-01",
                    },
                    {
                        "locator": source_d["locator"],
                        "content_digest": digest_d,
                        "span": "Sensor B reads five psi above sensor A.",
                    },
                ],
            },
        ]
    )
    updated = revise(
        corrected_draft,
        [f"{source_b['locator']}={digest_b}", f"{source_d['locator']}={digest_d}"],
        initial_revision["revision"],
    )
    assert updated.returncode == 0, updated.stderr
    updated_read = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-comparison",
        "--show",
        log_root=log_root,
    )
    assert json.loads(updated_read.stdout)["status"] == "current"
    assert "crossscopegamma" not in updated_read.stdout
    assert "obsoleteomega" not in updated_read.stdout
    neighbor_after = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-sensor-note",
        log_root=log_root,
    )
    assert json.loads(neighbor_after.stdout)["revision"] == neighbor_revision
    assert neighbor_path.read_bytes() == neighbor_bytes_before

    corrected = compare("corrected-current-fact", "correctedtheta")
    assert [
        item["locator"] for item in corrected["content"]["raw_evidence"]["results"]
    ] == [source_b["locator"]]
    assert [
        item["locator"] for item in corrected["content"]["derived_pages"]["results"]
    ] == [page_locator]
    cross_scope = compare("different-scope-candidate", "crossscopegamma")
    assert [
        item["locator"] for item in cross_scope["content"]["raw_evidence"]["results"]
    ] == [source_c["locator"]]
    assert cross_scope["content"]["derived_pages"]["results"] == []

    as_of = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "read",
        "fleet-alpha-comparison",
        "--as-of",
        initial_revision["created_at"],
        "--show",
        log_root=log_root,
    )
    assert as_of.returncode == 0, as_of.stderr
    as_of_payload = json.loads(as_of.stdout)
    assert as_of_payload["historical"] is True
    assert as_of_payload["revision"] == initial_revision["revision"]
    assert as_of_payload["status"] == "stale"
    assert "obsoleteomega" in as_of.stdout

    missing_locator = "feedback/missing/0123456789abcdef.md"
    missing_read = invoke(
        content_native, runtime, "k", "read", missing_locator, log_root=log_root
    )
    assert missing_read.returncode == 2
    assert json.loads(missing_read.stderr)["code"] == "knowledge_not_found"
    missing_page_draft = draft(
        [
            {
                "id": "missing-source",
                "text": "This claim has no available source bytes.",
                "sources": [
                    {
                        "locator": missing_locator,
                        "content_digest": "sha256:" + "0" * 64,
                        "span": "missing bytes",
                    }
                ],
            }
        ]
    )
    missing_page = invoke(
        content_native,
        runtime,
        "k",
        "wiki",
        "revise",
        "missing-source",
        "--allow-source",
        f"{missing_locator}={'sha256:' + '0' * 64}",
        "--stdin",
        body=json.dumps(missing_page_draft),
        log_root=log_root,
    )
    assert missing_page.returncode == 2
    assert json.loads(missing_page.stderr)["code"] == "knowledge_not_found"
    assert not (
        runtime / "spool/private-feedback/knowledge/wiki/missing-source/current.json"
    ).exists()

    permissions_checked = os.name != "posix"
    if os.name == "posix":
        spool = runtime / "spool/private-feedback"
        index_directory = runtime / "private-feedback-search"
        protected_paths = [
            spool,
            spool / source_a["locator"],
            index_directory,
            index_directory / "private-feedback.mv2",
            spool / "knowledge/wiki/fleet-alpha-comparison/current.json",
        ]
        permissions_checked = all(
            path.stat().st_mode & 0o077 == 0 for path in protected_paths
        )
        assert permissions_checked
    assert not log_root.exists()

    source_root = Path(__file__).resolve().parents[2]
    source_commit = subprocess.check_output(
        ["git", "-C", str(source_root), "rev-parse", "HEAD"], text=True
    ).strip()
    result_artifact = {
        "schema": "agent-canon.private-memory-comparison.v1",
        "run_id": str(time.time_ns()),
        "source_commit": source_commit,
        "fixture": "synthetic fleet-alpha/fleet-beta records and source-linked wiki revisions",
        "private_corpus_used": False,
        "remote_log_present": False,
        "comparisons": measurements,
        "checks": {
            "correction_removed_from_current": True,
            "old_revision_available_in_history_and_as_of": True,
            "different_scope_raw_candidate_recorded": True,
            "different_scope_absent_from_derived_page": True,
            "selected_allowlist_rejected_cross_scope_citation": json.loads(
                rejected_cross_scope.stderr
            )["code"]
            == "wiki_source_not_allowed",
            "superseded_contradictory_source_rejected": json.loads(
                contradictory.stderr
            )["code"]
            == "wiki_source_not_current",
            "adjacent_page_revision_and_bytes_unchanged": neighbor_path.read_bytes()
            == neighbor_bytes_before
            and json.loads(neighbor_after.stdout)["revision"] == neighbor_revision,
            "missing_bytes_rejected": True,
            "locator_readback_supported": True,
            "private_runtime_permissions_checked": permissions_checked,
        },
    }
    artifact_path = tmp_path / "raw-derived-comparison.json"
    artifact_bytes = (
        json.dumps(result_artifact, indent=2, sort_keys=True).encode() + b"\n"
    )
    artifact_path.write_bytes(artifact_bytes)
    assert json.loads(artifact_path.read_bytes()) == result_artifact


def test_private_wiki_partial_current_write_can_retry_without_exposing_orphan_revision(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    source_meta = metadata(
        invoke(native, runtime, "k", "add", "retry-source", "retryable source fact")
    )
    source_path = runtime / "spool/private-feedback" / source_meta["locator"]
    source_digest = "sha256:" + hashlib.sha256(source_path.read_bytes()).hexdigest()
    source_ref = f"{source_meta['locator']}={source_digest}"
    draft = {
        "schema": "agent-canon.private-wiki-page.v1",
        "title": "Retryable page",
        "scope": "retry fixture",
        "claims": [
            {
                "id": "claim-1",
                "text": "The retryable source fact is present.",
                "sources": [
                    {
                        "locator": source_meta["locator"],
                        "content_digest": source_digest,
                        "span": "retryable source fact",
                    }
                ],
            }
        ],
        "related_pages": [],
        "open_questions": [],
    }
    page_root = runtime / "spool/private-feedback/knowledge/wiki/retryable-page"
    current_directory = page_root / "current.json"
    current_directory.mkdir(parents=True)
    request_path = runtime / "spool/private-feedback/sync-request.json"
    request_before = request_path.read_bytes()

    interrupted = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "retryable-page",
        "--allow-source",
        source_ref,
        "--stdin",
        body=json.dumps(draft),
        log_root=log_root,
    )
    assert interrupted.returncode == 2
    assert json.loads(interrupted.stderr)["code"] == "storage_failed"
    snapshots = list((page_root / "revisions").glob("*.json"))
    assert len(snapshots) == 1
    orphan = json.loads(snapshots[0].read_text(encoding="utf-8"))
    revision = orphan["revision"]
    marker = page_root / "events" / f"{revision.removeprefix('sha256:')}.json"
    marker_absent_before_retry = not marker.exists()
    assert marker_absent_before_retry
    assert request_path.read_bytes() == request_before

    explicit_pending = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "retryable-page",
        "--revision",
        revision,
        log_root=log_root,
    )
    assert explicit_pending.returncode == 2
    assert json.loads(explicit_pending.stderr)["code"] == "wiki_revision_pending"
    as_of_pending = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "retryable-page",
        "--as-of",
        orphan["created_at"],
        log_root=log_root,
    )
    assert as_of_pending.returncode == 2
    assert json.loads(as_of_pending.stderr)["code"] == "wiki_revision_not_found"

    current_directory.rmdir()
    retried = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "revise",
        "retryable-page",
        "--allow-source",
        source_ref,
        "--stdin",
        body=json.dumps(draft),
        log_root=log_root,
    )
    assert retried.returncode == 0, retried.stderr
    receipt = json.loads(retried.stdout)
    assert receipt["status"] == "created"
    assert receipt["revision"] == revision
    assert receipt["sync_request"] == "reused"
    assert marker.is_file()
    current = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "retryable-page",
        log_root=log_root,
    )
    assert json.loads(current.stdout)["revision"] == revision
    assert request_path.read_bytes() == request_before
    source_root = Path(__file__).resolve().parents[2]
    source_commit = subprocess.check_output(
        ["git", "-C", str(source_root), "rev-parse", "HEAD"], text=True
    ).strip()
    result = {
        "schema": "agent-canon.private-wiki-retry-fixture.v1",
        "run_id": str(time.time_ns()),
        "source_commit": source_commit,
        "private_corpus_used": False,
        "partial_write": {
            "observed_error": json.loads(interrupted.stderr)["code"],
            "orphan_snapshot_sha256": hashlib.sha256(
                snapshots[0].read_bytes()
            ).hexdigest(),
            "commit_marker_absent_before_retry": marker_absent_before_retry,
            "explicit_revision_read_error": json.loads(explicit_pending.stderr)["code"],
            "as_of_read_error": json.loads(as_of_pending.stderr)["code"],
        },
        "retry": {
            "status": receipt["status"],
            "revision_matches_orphan": receipt["revision"] == revision,
            "commit_marker_present": marker.is_file(),
            "sync_request_reused": receipt["sync_request"] == "reused",
            "current_readback_revision": json.loads(current.stdout)["revision"],
        },
    }
    artifact_path = tmp_path / "wiki-partial-write-retry.json"
    artifact_bytes = json.dumps(result, indent=2, sort_keys=True).encode() + b"\n"
    artifact_path.write_bytes(artifact_bytes)
    assert json.loads(artifact_path.read_bytes()) == result


def test_corrupt_memvid_index_rebuilds_from_authorized_sources(
    content_native: str, tmp_path: Path
) -> None:
    native = content_native
    runtime = tmp_path / "runtime"
    metadata(invoke(native, runtime, "f", "add", "topic", "rebuildable anchor phrase"))
    log_root = tmp_path / "private-log"
    first = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "anchor",
        log_root=log_root,
    )
    assert first.returncode == 0, first.stderr
    index = runtime / "private-feedback-search/private-feedback.mv2"
    committed = index.read_bytes()
    assert len(committed) > 4096 + 128
    index.write_bytes(committed[: 4096 + 128])
    staging = index.parent / ".private-feedback.stage.mv2"
    staging.write_bytes(b"left by interrupted rebuild")
    rebuilt = invoke(
        native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "anchor",
        log_root=log_root,
    )
    assert rebuilt.returncode == 0, rebuilt.stderr
    assert json.loads(rebuilt.stdout)["results"] == json.loads(first.stdout)["results"]
    assert not staging.exists()
    assert {path.name for path in index.parent.iterdir()} == {index.name}


def test_use_requires_same_digest_in_distinct_scopes(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    candidate = log_root / "knowledge/topics/topic/candidate.md"
    candidate.parent.mkdir(parents=True)
    candidate.write_text("candidate A\n", encoding="utf-8")

    first = metadata(
        invoke(native, runtime, "k", "use", "topic", "--task", "t1", log_root=log_root)
    )
    repeated = metadata(
        invoke(
            native,
            runtime,
            "k",
            "use",
            "topic",
            "--run",
            "r1b",
            "--task",
            "t1",
            log_root=log_root,
        )
    )
    assert first["status"] == "used"
    assert repeated["status"] == "duplicate"
    assert not (runtime / "private-skills/topic/SKILL.md").exists()

    candidate.write_text("candidate B\n", encoding="utf-8")
    different_digest = metadata(
        invoke(native, runtime, "k", "use", "topic", "--task", "t2", log_root=log_root)
    )
    assert different_digest["promotion"] == "none"
    assert not (runtime / "private-skills/topic/SKILL.md").exists()

    second_scope = metadata(
        invoke(native, runtime, "k", "use", "topic", "--task", "t3", log_root=log_root)
    )
    assert second_scope["promotion"] == "private-skill-candidate"
    skill = (runtime / "private-skills/topic/SKILL.md").read_text(encoding="utf-8")
    assert "candidate B" in skill
    assert "candidate A" not in skill
    assert "Repeated explicit uses" in skill


def test_use_requires_an_explicit_task_or_run_scope(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    candidate = log_root / "knowledge/topics/topic/candidate.md"
    candidate.parent.mkdir(parents=True)
    candidate.write_text("candidate\n", encoding="utf-8")
    result = invoke(
        native,
        runtime,
        "k",
        "use",
        "topic",
        log_root=log_root,
        extra_env={"AGENT_CANON_RUN_ID": "", "AGENT_CANON_TASK_ID": ""},
    )
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "scope_required"
    assert not (
        runtime / "spool/private-feedback/knowledge/topics/topic/use-receipt.md"
    ).exists()


def test_invalid_request_and_existing_content_are_preserved(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    request = runtime / "spool/private-feedback/sync-request.json"
    request.parent.mkdir(parents=True)
    request.write_bytes(b'{"schema":"wrong"}\n')
    result = invoke(native, runtime, "k", "sync")
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "sync_request_invalid"
    assert request.read_bytes() == b'{"schema":"wrong"}\n'
    request.unlink()  # The test owns this invalid fixture, not the product.
    metadata(invoke(native, runtime, "k", "add", "topic", "first"))
    candidate = runtime / "spool/private-feedback/knowledge/topics/topic/candidate.md"
    before = candidate.read_bytes()
    result = invoke(native, runtime, "k", "add", "topic", "different")
    assert result.returncode == 2
    assert json.loads(result.stderr)["code"] == "content_conflict"
    assert candidate.read_bytes() == before


@contextmanager
def independent_lock(runtime: Path) -> Iterator[Path]:
    """Hold the host protocol lock without importing product implementation."""
    path = runtime / "spool/.private-feedback.lock"
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a+b") as handle:
        if path.stat().st_size == 0:
            handle.write(b"\0")
            handle.flush()
        handle.seek(0)
        if os.name == "nt":
            import msvcrt

            msvcrt.locking(handle.fileno(), msvcrt.LK_LOCK, 1)
        else:
            import fcntl

            fcntl.flock(handle.fileno(), fcntl.LOCK_EX)
        try:
            yield path
        finally:
            if os.name == "nt":
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)


def test_native_writer_waits_for_independent_host_lock(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    record_root = runtime / "spool/private-feedback"
    writer = None
    try:
        with independent_lock(runtime) as lock_path:
            writer = subprocess.Popen(
                [
                    native,
                    "f",
                    "add",
                    "concurrent",
                    "new bytes",
                    "--runtime-root",
                    str(runtime),
                ],
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            )
            deadline = time.monotonic() + 5
            while (
                not record_root.is_dir()
                and writer.poll() is None
                and time.monotonic() < deadline
            ):
                time.sleep(0.01)
            assert record_root.is_dir(), "writer did not reach the spool boundary"
            with pytest.raises(subprocess.TimeoutExpired):
                writer.wait(timeout=0.2)
            assert not (record_root / "feedback/concurrent").exists()
        stdout, stderr = writer.communicate(timeout=5)
        assert writer.returncode == 0, stderr
        assert "new bytes" not in stdout + stderr
        assert (record_root / "feedback/concurrent").is_dir()
        assert (record_root / "sync-request.json").is_file()
        assert lock_path.read_bytes() == b"\0"
    finally:
        if writer is not None and writer.poll() is None:
            writer.kill()
            writer.communicate()


def test_concurrent_records_share_one_valid_request(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    writers = [
        subprocess.Popen(
            [
                native,
                "f",
                "add",
                f"topic-{index}",
                f"record-{index}",
                "--runtime-root",
                str(runtime),
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        for index in range(4)
    ]
    try:
        for writer in writers:
            stdout, stderr = writer.communicate(timeout=10)
            assert writer.returncode == 0, stderr
            assert "record-" not in stdout + stderr
        records = list((runtime / "spool/private-feedback/feedback").rglob("*.md"))
        assert len(records) == 4
        request = json.loads(
            (runtime / "spool/private-feedback/sync-request.json").read_text()
        )
        assert request["schema"] == SCHEMA
        assert request["operation"] == "sync"
    finally:
        for writer in writers:
            if writer.poll() is None:
                writer.kill()
                writer.communicate()
