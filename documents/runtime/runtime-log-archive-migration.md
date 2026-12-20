<!--
@dependency-start
contract reference
responsibility Documents how to move AgentCanon in-tree hook and eval logs into the external runtime log archive.
upstream design runtime-log-archive.md runtime log archive ownership and branch policy
upstream design ../conventions/coding-conventions-logging.md JSONL logging convention
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs imports and pushes legacy hook JSONL and eval reports
downstream design ../../eval/definitions/README.md points readers away from in-tree result paths
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs validates mounted archive JSONL and eval reports
@dependency-end
-->

# Runtime Log Archive Migration

One-time import of old `agents/evals/results/` only. The [steady-state archive](runtime-log-archive.md) owns publication; the archive repository owns its refs, legacy inventory and migration decisions. Follow [result retention](../experiments/result-log-retention-and-visualization.md) for other artifacts.

## Reader Map

Use the selected migration/readback steps below. No legacy-ref rewrite, deletion or merge is authorized by the ordinary bootstrap lifecycle.

## Required Future Migration Steps

1. Review the log repository's owner inventory of `logs/*` and `main` legacy imports. Generate it there with `python3 tools/runtime_log_policy.py --root . inventory --output docs/migration/legacy-inventory.json`.
1. In the explicitly selected source list old hook JSONL/eval Markdown. Record each selected legacy branch, normalized source remote, expected source HEAD and destination stable branch in the authority manifest.
1. Execute only a separately reviewed migration with that manifest: match expected source HEAD, compare copies/digests, append `legacy-import/import-index.jsonl` and push without force. Preserve source snapshots on any failure.
1. Verify each destination remote head/tree/ref, import index and exact blob contents. Only `import-legacy --delete-source` and `import-eval-results --delete-source` may remove mapped source files after successful archive commit/push/readback. Normal sync/push cannot delete; a listed, unmapped source remains.
1. Retain legacy refs and main import data until the archive owner explicitly authorizes retention changes.

## Current Migration Evidence

The 2026-05-25 AgentCanon import moved historic hook JSONL and accumulated eval reports to archive `legacy-import/{hook-runs,eval-results}/`; consult `legacy-import/import-index.jsonl` for exact mappings. Unmapped files (such as the hook-runs README) stay. Link-audit diagnostics are task-scoped docs-check evidence, not source-local reports or hook JSONL.

## Failure Handling

On differing destination content, stop before source deletion. Keep all JSONL lines during conflict resolution even when the union merge driver is configured. Use `runtime-log-archive-git status --porcelain` for unrelated archive dirt; resolve those changes through their owner before continuing.
