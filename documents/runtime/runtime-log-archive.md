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

Runtime evidence is stored outside the AgentCanon source tree. Producers may
keep pending input under the bootstrap-owned ignored `<control-root>/.runtime/`
spool. Published evals, Codex runtime summaries, task bundles, and selected
reports go to the external
[`iwashita-nozomu/agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository. The source tree has no archive or generated-report fallback.

The log repository owns archive layout, branch, retention, and legacy policy.
AgentCanon owns producer spools, publication requests, and readback. Its
`runtime_spool_boundary` allows only `locks/` and `spool/` below the exact
control-root `.runtime` path or an explicitly selected runtime root. Archive
outputs use the external archive root.

## Reader map and paths

- `tools/bin/agent-canon runtime-log-archive-git <command>` manages archive state and publication.
- `tools/bin/agent-canon eval-accumulation-check` checks canonical eval reports and repository-scoped hook logs.
- `tools/bin/agent-canon export-codex-runtime-summary` publishes a bounded, prompt-free summary and cross-chat index.
- `agent-canon historical-skill-usage-read --path <file>` reads retained historical usage records.

Use [Standalone Bootstrap and Shared Tool Runtime](bootstrap-runtime.md) for
the command family. Legacy imports and unscoped historical hook files are
provenance, not current acceptance evidence. Existing runtime-local OAT
records remain optional historical Eval artifacts and are not uploaded.

## Operational responsibility and delivery routing

The host scheduler retries evidence already produced by selected producers.
The current entrypoint is `agent-canon-sync.timer` and its one-shot service
under `bootstrap/host/scheduler/systemd/user/`. A source refresh and archive
publication have independent results. The archive repository is the passive
destination, while existing publisher adapters own snapshot, append, push,
remote readback, and pending-input retention.

No expected record means the selected producer owns the issue. Pending evidence
or missing retry belongs to the scheduler and publisher. Archive layout,
retention, and migration belong to the log repository policy owner. Analysis
and dashboard interpretation remain with their existing owners. Use the
selected producer and its existing route. Do not invent evidence or add a
second scheduler, queue, or publisher.

Private feedback and Issue receipts use the private archive route described in
[`private-feedback-knowledge.md`](private-feedback-knowledge.md). Receipts
contain publication metadata only. Failed or uncertain publication retains the
pending packet. Raw feedback and reusable knowledge are not uploaded by the
runtime sync route.

## Collection contract

### Selected Main Eval collection

Role evaluation runs only when its existing main-branch workflow is explicitly
dispatched. An ordinary main push does not collect a report. The run identity
is `main-<sha>-<run>-<attempt>`. A successful collection includes a successful
result for each registered producer, its nonempty family report, and producer
logs. Incomplete collection fails and is retained as diagnostic evidence.

The host scheduler selects eligible Actions artifacts through the configured
GitHub connection. The archive publisher validates source and run identity,
appends original bytes, and verifies remote ref, tree, and blob readback.
Acknowledged remote collections provide deduplication. Collection artifacts
expire after seven days in Actions, so undelivered evidence remains a delivery
failure for the CI owner to recover.

### Collection fields and source boundary

The selected Eval writes `agent_canon.eval_collection.v1` into an external
runner spool. Hook and runtime producers use the same external boundary and
append immutable records or content-addressed files. Producers must run with
their source target read-only. Collection and receipt data must not contain
secrets, authorization headers, credential values, or raw embedding payloads.

## Publication sequence

The normal host `runtime-log-archive-git sync --include-main-evals` consumes
selected main Eval artifacts. To publish a previously collected bundle, use the
existing archive owner with its exact source, canon, runtime, and spool roots.

```bash
agent-canon runtime-log-archive-git --source-root <source> \
  --canon-root <canon> --runtime-root <runtime> \
  archive-eval --spool-root <spool> --run-id <run-id>
```

The publisher validates the bundle, leases the archive checkout, appends and
commits immutable data, pushes without force, then reads back the remote ref,
tree, and blobs. Network and credentials remain in the host adapter. The
resident tool container remains offline. A failed or uncertain publication
retains the original spool and request for retry. A local commit alone does not
prove delivery.

## Branch and retention ownership

AgentCanon does not invent or switch archive branches. It follows the
log-repository policy and does not migrate, prune, rewrite, merge, or delete
archive history during tool execution. Legacy data stays under its existing
policy.

## Report and eval migration

Generated evidence may be removed from a source checkout only after its owner
has archived and read back the original bytes. Canonical design evidence stays
in source. Migration of historical archive data is separate from normal sync
and requires the log repository policy owner.

## Local bare-remote end-to-end test

The native archive tests exercise collection, publication, duplicate replay,
collision, and remote readback against a local bare Git remote.

## Status and recovery

`bootstrap status` reports resident state. `runtime-log-archive-git status`
reports archive checkout state. Neither is evidence that an individual run was
published. Use the selected publisher's result and remote readback. Keep the
same source and bundle when retrying. If identity, branch, or checkout state
cannot be verified, retain the input and resolve it with the owning route.

## Ownership

[Issue #841](https://github.com/iwashita-nozomu/agent-canon/issues/841) owns
local collection, source-side-effect boundaries, and publication lifecycle.
[Issue #821](https://github.com/iwashita-nozomu/agent-canon/issues/821) owns
prebuilt artifact distribution, not runtime archive semantics.
