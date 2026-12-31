"""Native private-feedback safety and persistence contracts."""

# @dependency-start
# contract test
# responsibility Verifies private storage, body-free output, scoped derivation, and lock interoperability.
# upstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs native behavior
# upstream design ../../documents/runtime/private-feedback-knowledge.md storage contract
# @dependency-end

from __future__ import annotations

import hashlib
import json
import os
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
    executable = os.environ.get("AGENT_CANON_NATIVE_BIN") or shutil.which("agent-canon")
    if not executable:
        raise RuntimeError(
            "Set AGENT_CANON_NATIVE_BIN to the candidate native executable"
        )
    return executable


@pytest.fixture(scope="session")
def content_native(native: str, tmp_path_factory: pytest.TempPathFactory) -> str:
    root = tmp_path_factory.mktemp("private-content-provider")
    probe = invoke(
        native,
        root / "runtime",
        "k",
        "search",
        "--content",
        "--query",
        "probe",
        log_root=root / "missing-log",
    )
    if (
        probe.returncode == 2
        and json.loads(probe.stderr).get("code") == "content_search_unavailable"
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
    args = [native, argv[0], "--runtime-root", str(runtime)]
    args.extend(["--log-root", str(log_root or runtime.parent / "private-log")])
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


def receipt(result: subprocess.CompletedProcess[str]) -> dict[str, object]:
    assert result.returncode == 0, result.stderr
    assert result.stderr == ""
    return json.loads(result.stdout.splitlines()[0])


def add(
    native: str,
    runtime: Path,
    topic: str,
    body: str,
    *,
    family: str = "k",
    log_root: Path | None = None,
    options: tuple[str, ...] = (),
) -> dict[str, object]:
    return receipt(
        invoke(
            native,
            runtime,
            family,
            "add",
            topic,
            *options,
            "--stdin",
            body=body,
            log_root=log_root,
        )
    )


def record_path(runtime: Path, item: dict[str, object]) -> Path:
    return runtime / "spool/private-feedback" / str(item["locator"])


def sha256(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def wiki_draft(locator: str, digest: str, span: str, text: str) -> dict[str, object]:
    return {
        "schema": "agent-canon.private-wiki-page.v1",
        "title": "Private source-backed page",
        "scope": "synthetic fixture",
        "claims": [
            {
                "id": "claim-1",
                "text": text,
                "sources": [
                    {"locator": locator, "content_digest": digest, "span": span}
                ],
            }
        ],
        "related_pages": [],
        "open_questions": [],
    }


def revise_wiki(
    native: str,
    runtime: Path,
    log_root: Path,
    page: str,
    allow: str,
    draft: dict[str, object],
    base: str | None = None,
) -> subprocess.CompletedProcess[str]:
    args = ["k", "wiki", "revise", page, "--allow-source", allow]
    if base is not None:
        args.extend(["--base-revision", base])
    return invoke(
        native, runtime, *args, "--stdin", body=json.dumps(draft), log_root=log_root
    )


def test_add_read_search_and_sync_keep_private_bodies_out_of_receipts(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    body = "fixture-private phrase, never in metadata output"
    item = add(native, runtime, "topic", body)
    record = record_path(runtime, item)
    assert record.read_text(encoding="utf-8").endswith("\n\n" + body + "\n")
    assert (
        item["content_digest"]
        == "sha256:" + hashlib.sha256((body + "\n").encode()).hexdigest()
    )
    assert body not in json.dumps(item)
    if os.name == "posix":
        spool = runtime / "spool/private-feedback"
        assert spool.stat().st_mode & 0o077 == 0
        assert record.stat().st_mode & 0o077 == 0

    request = runtime / "spool/private-feedback/sync-request.json"
    payload = json.loads(request.read_text(encoding="utf-8"))
    assert payload["schema"] == SCHEMA and payload["source_commit"] == "a" * 40
    assert body not in request.read_text(encoding="utf-8")
    before = request.read_bytes()
    assert receipt(invoke(native, runtime, "f", "sync"))["request_reused"] == "yes"
    assert request.read_bytes() == before

    hidden = invoke(native, runtime, "k", "read", "topic", log_root=log_root)
    assert body not in hidden.stdout + hidden.stderr
    shown = invoke(native, runtime, "k", "read", "topic", "--show", log_root=log_root)
    assert body in shown.stdout
    searched = invoke(
        native, runtime, "k", "search", "--query", "topic", log_root=log_root
    )
    assert body not in searched.stdout + searched.stderr
    assert any(
        row["content_digest"] == sha256(record)
        for row in json.loads(searched.stdout)["results"]
    )
    assert not (
        runtime / "spool/private-feedback/knowledge/topics/topic/use-receipt.md"
    ).exists()


def test_secret_rejection_and_invalid_writes_preserve_existing_bytes(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    item = add(native, runtime, "topic", "original private bytes")
    record = record_path(runtime, item)
    before = record.read_bytes()
    conflict = invoke(native, runtime, "k", "add", "topic", "replacement")
    assert conflict.returncode == 2
    assert record.read_bytes() == before

    secret_runtime = tmp_path / "secret-runtime"
    secret = "token=fixture-secret-value"
    rejected = invoke(
        native, secret_runtime, "f", "add", "secret", "--stdin", body=secret
    )
    assert rejected.returncode == 2
    assert secret not in rejected.stdout + rejected.stderr
    assert not secret_runtime.exists()

    request = runtime / "spool/private-feedback/sync-request.json"
    invalid = b'{"schema":"wrong"}\n'
    request.write_bytes(invalid)
    failed_sync = invoke(native, runtime, "k", "sync")
    assert failed_sync.returncode == 2
    assert request.read_bytes() == invalid


def test_structured_capture_keeps_scope_and_size_boundaries(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    body = (
        "source=user target=agent-log action=knowledge_record runtime_feedback=observed"
    )
    item = receipt(
        invoke(
            native,
            runtime,
            "f",
            "capture",
            "--structured-log",
            "--stdin",
            "--run",
            "run-1",
            body=body,
            extra_env={"AGENT_CANON_TASK_ID": "ambient-task"},
        )
    )
    assert item["input_mode"] == "structured-log" and item["run"] == "run-1"
    assert item["task"] == "" and item["status"] == "observed"
    assert body not in json.dumps(item)
    assert body in record_path(runtime, item).read_text(encoding="utf-8")

    oversized_runtime = tmp_path / "oversized-runtime"
    oversized = invoke(
        native,
        oversized_runtime,
        "f",
        "capture",
        "--structured-log",
        "--stdin",
        body="あ" * 6000,
    )
    assert oversized.returncode == 2
    assert not oversized_runtime.exists()


def test_private_promotion_uses_two_distinct_scopes_for_one_digest(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    candidate = log_root / "knowledge/topics/topic/candidate.md"
    candidate.parent.mkdir(parents=True)
    candidate.write_text("candidate A\n", encoding="utf-8")
    first = receipt(
        invoke(native, runtime, "k", "use", "topic", "--task", "t1", log_root=log_root)
    )
    duplicate = receipt(
        invoke(
            native,
            runtime,
            "k",
            "use",
            "topic",
            "--run",
            "r2",
            "--task",
            "t1",
            log_root=log_root,
        )
    )
    assert first["status"] == "used" and duplicate["status"] == "duplicate"
    assert not (runtime / "private-skills/topic/SKILL.md").exists()

    candidate.write_text("candidate B\n", encoding="utf-8")
    changed = receipt(
        invoke(native, runtime, "k", "use", "topic", "--task", "t2", log_root=log_root)
    )
    assert changed["promotion"] == "none"
    promoted = receipt(
        invoke(native, runtime, "k", "use", "topic", "--task", "t3", log_root=log_root)
    )
    skill = (runtime / "private-skills/topic/SKILL.md").read_text(encoding="utf-8")
    assert promoted["promotion"] == "private-skill-candidate"
    assert "candidate B" in skill and "candidate A" not in skill
    assert "not public AgentCanon policy" in skill


def test_wiki_requires_selected_sources_and_lints_superseded_citations(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    source = add(native, runtime, "source", "original source phrase")
    source_digest = sha256(record_path(runtime, source))
    draft = wiki_draft(
        str(source["locator"]),
        source_digest,
        "original source phrase",
        "derived private claim",
    )
    created = revise_wiki(
        native,
        runtime,
        log_root,
        "derived",
        f"{source['locator']}={source_digest}",
        draft,
    )
    page = receipt(created)
    metadata_read = invoke(
        native, runtime, "k", "wiki", "read", "derived", log_root=log_root
    )
    shown_read = invoke(
        native, runtime, "k", "wiki", "read", "derived", "--show", log_root=log_root
    )
    assert "content" not in json.loads(metadata_read.stdout)
    assert (
        json.loads(shown_read.stdout)["content"]["claims"][0]["text"]
        == "derived private claim"
    )

    replacement = add(
        native,
        runtime,
        "source-correction",
        "corrected source phrase",
        options=("--supersedes", f"{source['locator']}={source_digest}"),
        log_root=log_root,
    )
    wrong_draft = wiki_draft(
        str(replacement["locator"]),
        str(replacement["content_digest"]),
        "corrected source phrase",
        "unselected claim",
    )
    unselected = revise_wiki(
        native,
        runtime,
        log_root,
        "derived",
        f"{source['locator']}={source_digest}",
        wrong_draft,
        str(page["revision"]),
    )
    assert unselected.returncode == 2
    lint = invoke(native, runtime, "k", "wiki", "lint", "derived", log_root=log_root)
    assert json.loads(lint.stdout)["status"] == "stale"
    assert str(source["locator"]) in json.dumps(json.loads(lint.stdout))

    missing_locator, missing_digest = "feedback/missing/record.md", "sha256:" + "0" * 64
    missing_draft = wiki_draft(
        missing_locator, missing_digest, "missing bytes", "unavailable claim"
    )
    missing = revise_wiki(
        native,
        runtime,
        log_root,
        "missing-source",
        f"{missing_locator}={missing_digest}",
        missing_draft,
    )
    assert missing.returncode == 2
    assert not (
        runtime / "spool/private-feedback/knowledge/wiki/missing-source/current.json"
    ).exists()


def test_wiki_partial_pointer_write_stays_invisible_until_retry(
    native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    source = add(native, runtime, "source", "retryable source fact")
    digest = sha256(record_path(runtime, source))
    allow = f"{source['locator']}={digest}"
    draft = wiki_draft(
        str(source["locator"]), digest, "retryable source fact", "private claim"
    )
    page_root = runtime / "spool/private-feedback/knowledge/wiki/retryable"
    (page_root / "current.json").mkdir(parents=True)
    request = runtime / "spool/private-feedback/sync-request.json"
    request_before = request.read_bytes()

    failed = revise_wiki(native, runtime, log_root, "retryable", allow, draft)
    assert failed.returncode == 2
    snapshots = list((page_root / "revisions").glob("*.json"))
    assert len(snapshots) == 1
    revision = json.loads(snapshots[0].read_text(encoding="utf-8"))["revision"]
    marker = page_root / "events" / f"{revision.removeprefix('sha256:')}.json"
    assert not marker.exists()
    assert request.read_bytes() == request_before
    hidden = invoke(
        native,
        runtime,
        "k",
        "wiki",
        "read",
        "retryable",
        "--revision",
        revision,
        log_root=log_root,
    )
    assert hidden.returncode == 2

    (page_root / "current.json").rmdir()
    retried = receipt(revise_wiki(native, runtime, log_root, "retryable", allow, draft))
    assert retried["revision"] == revision and marker.is_file()
    current = invoke(
        native, runtime, "k", "wiki", "read", "retryable", log_root=log_root
    )
    assert json.loads(current.stdout)["revision"] == revision
    assert request.read_bytes() == request_before


def test_content_index_is_local_body_free_and_tracks_current_history(
    content_native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    item = add(content_native, runtime, "topic", "oldindexphrase", log_root=log_root)
    record = record_path(runtime, item)
    first = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "oldindexphrase",
        log_root=log_root,
    )
    payload = json.loads(first.stdout)
    assert first.returncode == 0
    assert payload["results"][0]["locator"] == item["locator"]
    assert payload["results"][0]["content_digest"] == sha256(record)
    assert "snippet" not in payload["results"][0]
    assert "oldindexphrase" not in first.stdout + first.stderr
    index_dir = runtime / "private-feedback-search"
    index = index_dir / "private-feedback.mv2"
    if os.name == "posix":
        assert index_dir.stat().st_mode & 0o077 == 0
        assert index.stat().st_mode & 0o077 == 0

    record.write_text(
        record.read_text(encoding="utf-8").replace("oldindexphrase", "newindexphrase"),
        encoding="utf-8",
    )
    current = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "newindexphrase",
        log_root=log_root,
    )
    assert json.loads(current.stdout)["results"][0]["historical"] is False
    missing = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "oldindexphrase",
        log_root=log_root,
    )
    assert all(
        row["locator"] != item["locator"]
        for row in json.loads(missing.stdout)["results"]
    )
    history = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--history",
        "--query",
        "oldindexphrase",
        log_root=log_root,
    )
    assert any(
        row["locator"] == item["locator"] and row["historical"]
        for row in json.loads(history.stdout)["results"]
    )

    committed = index.read_bytes()
    index.write_bytes(committed[: len(committed) // 2])
    staging = index_dir / ".private-feedback.stage.mv2"
    staging.write_bytes(b"interrupted rebuild")
    rebuilt = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "newindexphrase",
        log_root=log_root,
    )
    assert json.loads(rebuilt.stdout)["results"][0]["locator"] == item["locator"]
    assert {path.name for path in index_dir.iterdir()} == {index.name}


def test_large_index_reopens_without_sidecars(
    content_native: str, tmp_path: Path
) -> None:
    runtime, log_root = tmp_path / "runtime", tmp_path / "private-log"
    body = "ordinary fixture words " * 7000 + " walmarkerphrase"
    item = add(content_native, runtime, "large", body, log_root=log_root)
    first = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "walmarkerphrase",
        log_root=log_root,
    )
    assert json.loads(first.stdout)["results"][0]["locator"] == item["locator"]
    index_dir = runtime / "private-feedback-search"
    index = index_dir / "private-feedback.mv2"
    assert index.stat().st_size > 64 * 1024
    second = invoke(
        content_native,
        runtime,
        "k",
        "search",
        "--content",
        "--query",
        "walmarkerphrase",
        log_root=log_root,
    )
    assert json.loads(second.stdout)["results"][0]["locator"] == item["locator"]
    assert (
        json.loads(second.stdout)["index_frames"]
        == json.loads(first.stdout)["index_frames"]
    )
    assert {path.name for path in index_dir.iterdir()} == {index.name}


@contextmanager
def independent_lock(runtime: Path) -> Iterator[None]:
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
            yield
        finally:
            if os.name == "nt":
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
            else:
                fcntl.flock(handle.fileno(), fcntl.LOCK_UN)


def test_host_lock_blocks_mutation_and_concurrent_writes_keep_all_records(
    native: str, tmp_path: Path
) -> None:
    runtime = tmp_path / "runtime"
    record = runtime / "spool/private-feedback/feedback/locked"
    with independent_lock(runtime):
        writer = subprocess.Popen(
            [
                native,
                "f",
                "add",
                "locked",
                "private lock phrase",
                "--runtime-root",
                str(runtime),
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        deadline = time.monotonic() + 3
        while (
            not (runtime / "spool/private-feedback").is_dir()
            and writer.poll() is None
            and time.monotonic() < deadline
        ):
            time.sleep(0.01)
        assert not record.exists()
        with pytest.raises(subprocess.TimeoutExpired):
            writer.wait(timeout=0.1)
    stdout, stderr = writer.communicate(timeout=5)
    assert writer.returncode == 0, stderr
    assert "private lock phrase" not in stdout + stderr
    assert record.is_dir()

    writers = [
        subprocess.Popen(
            [
                native,
                "f",
                "add",
                f"topic-{n}",
                f"private-body-{n}",
                "--runtime-root",
                str(runtime),
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        for n in range(3)
    ]
    try:
        for process in writers:
            stdout, stderr = process.communicate(timeout=10)
            assert process.returncode == 0, stderr
            assert "private-body-" not in stdout + stderr
    finally:
        for process in writers:
            if process.poll() is None:
                process.kill()
                process.communicate()
    records = list((runtime / "spool/private-feedback/feedback").rglob("*.md"))
    request = json.loads(
        (runtime / "spool/private-feedback/sync-request.json").read_text()
    )
    assert len(records) == 4
    assert request["schema"] == SCHEMA and request["operation"] == "sync"
