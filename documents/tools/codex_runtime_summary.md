<!--
@dependency-start
contract reference
responsibility Documents the native Codex runtime summary exporter and its external archive effects.
upstream design ../runtime/runtime-log-archive.md owns archive placement and privacy policy
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_runtime_summary.rs exports the summary records
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_boundary.rs validates and appends external artifacts
downstream implementation ../../tools/catalog.yaml registers the native command
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/support/accumulation.rs preserves raw-input behavior
@dependency-end
-->

# Codex Runtime Summary Export

Appends bounded per-chat records to `codex-runtime/<repository>/summary.jsonl` in the [external archive](../runtime/runtime-log-archive.md), not source. Each record contains its thread and actual AgentCanon revision. Earlier split log files remain readable historical records. Selected history JSONL, SQLite logs and optional legacy sessions are inputs; prompt contents are never copied. Default scope is `CODEX_HOME` or `~/.codex`, current `CODEX_THREAD_ID`, last five days. Summary ID ignores `recorded_at` for idempotent replay.

```bash
tools/bin/agent-canon export-codex-runtime-summary --source-root <source> --canon-root <canon> \
  --thread-id <id> --history-jsonl <history.jsonl> --sqlite-log <logs_2.sqlite> --recent-days 5
```

Use `--all-threads` for discovery, repeat `--session-glob` for Python-style legacy matching, `--all-time` to remove age filter. `--output` overrides the log path; `--dry-run` writes nothing; `--print-json` emits payload before status lines. Supply `AGENT_CANON_RUNTIME_ROOT` or the existing archive mount; the same runtime write boundary applies.
