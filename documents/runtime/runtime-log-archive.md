<!--
@dependency-start
contract agent-runtime
responsibility Defines runtime evidence collection and external archive publication.
upstream design bootstrap-runtime.md shared runtime boundary
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs resolves archive paths
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs publishes archive data
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs checks eval completeness
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_runtime_summary.rs exports runtime summaries
downstream design runtime-log-archive-migration.md records legacy migration boundary
@dependency-end
-->

# Runtime Log Archive

The [host scheduler](bootstrap-runtime.md) delivers evidence to
[agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log).
AgentCanon keeps pending input under `spool/` and coordinates writers under
`locks/` in the selected runtime. The log repository owns archive branches,
retention and [migration](runtime-log-archive-migration.md).

## Commands

- `agent-canon runtime-log-archive-git status` reports archive checkout state.
- `agent-canon eval-accumulation-check` checks Eval reports and repository-scoped hook logs.
- `agent-canon export-codex-runtime-summary` exports bounded per-chat records into one repository summary log.
- `agent-canon historical-skill-usage-read --path <file>` reads retained historical records.

[Private feedback](private-feedback-knowledge.md) uses its own storage route.
Publication receipts contain metadata only. Credentials and private material stay with the host.

## Collection contract

The [main workflow](../../.github/workflows/agent-canon-static-gates.yml) runs the role
evaluator on explicit dispatch against `main`. It writes an `agent_canon.eval_collection.v1`
bundle with ID `main-<sha>-<run>-<attempt>` to an external spool. Successful collection
requires the producer to succeed and supply a nonempty report and logs. Failed collections
retain diagnostic evidence. Actions keeps the uploaded collection for seven days.

## Publication sequence

The host runs `runtime-log-archive-git sync --include-main-evals` to retrieve eligible bundles.
For a previously collected bundle use the same publisher.

```bash
agent-canon runtime-log-archive-git --source-root <source> \
  --canon-root <canon> --runtime-root <runtime> \
  archive-eval --spool-root <spool> --run-id <run-id>
```

The publisher verifies source and run identity, appends the original bytes under
a [checkout lock](../design/runtime-log-repository-lifecycle.md), pushes, then
confirms the remote ref, tree and blobs. That confirmation identifies delivered
runs on subsequent attempts. A failure retains the spool and request for retry.
