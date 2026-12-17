<!--
@dependency-start
contract agent-runtime
responsibility Defines external AgentCanon hook, eval, runtime-summary, and report archive publication.
upstream design bootstrap-runtime.md shared runtime boundary
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs external path resolver
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs canonical native archive publisher
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs eval completeness gate
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_runtime_summary.rs exports bounded Codex runtime summaries
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/oat_diagnosis.rs writes a selected local-only Eval family
downstream design runtime-log-archive-migration.md archive migration route
@dependency-end
-->

# Runtime Log Archive

AgentCanon runtime evidence is runtime state. Hook events and pending
collection inputs use the bootstrap-owned ignored `<control-root>/.runtime/`
spool/control paths; accumulated evals, Codex runtime summaries, and archived
task bundles are published to the separate
[`iwashita-nozomu/agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository. Outside that exact `.runtime/` directory, they are not written to
the AgentCanon source checkout, a parent repository, a vendor directory, or a
source-local `.agent-canon` fallback.

The general `RuntimeArtifactBoundary` remains source-local-output-safe. The
archive transaction has one explicitly named `runtime_spool_boundary` for the
bootstrap-owned exact `<source-root>/.runtime` path or an external runtime
root; it admits only `locks/` and `spool/` descendants for transaction control
and pending inputs. Archive and report output always uses the explicit external
`context.archive_root`.
In particular, the transaction never creates `.runtime/archive/`, and another
source child, runtime root, or symlink cannot use this exception.

The log repository owns its branch, append-only layout, retention, and legacy
import policy. AgentCanon owns only the local spool, archive checkout lease,
typed publication request, receipt, and readback needed by its runtime. This
document does not duplicate policy owned by the log repository.

## Reader map and paths

Start with [Standalone Bootstrap And Shared Tool Runtime](bootstrap-runtime.md)
for the command family and lifecycle. Use
`eval_archive_paths.rs` for path resolution and
`tools/bin/agent-canon runtime-log-archive-git <command>` for archive state, clone, commit, push, and
readback. Use `tools/bin/agent-canon eval-accumulation-check` to validate the external archive.
Use `tools/bin/agent-canon export-codex-runtime-summary` to append a bounded,
prompt-free Codex runtime summary and cross-chat index through the native
external-runtime boundary.
Archived `skill_usage.jsonl` remains historical evidence.
`agent-canon historical-skill-usage-read --path <file>` reads it and reports
accepted, malformed, and ignored records through the current native reader.

Given:

```text
ROOT=<authorized-parent-root>
INSTALL_ROOT=/path/to/agent-canon
RUNTIME=$INSTALL_ROOT/.runtime
```

the runtime-local layout is:

```text
$RUNTIME/
  spool/<run-id>/                 # pending eval inputs (separate root spool)
  container-state/
    spool/<run-id>/               # host staging copy for eval publication
    spool/private-feedback/       # host staging copy for private feedback
  tasks/<task-id>/                # logs, reports, locks, receipts
  codex-home/                     # managed isolated Codex surfaces
  eval-results/oat-step-diagnosis/diagnoses.jsonl  # optional local OAT Eval-family artifacts

$INSTALL_ROOT_PARENT/agent-canon-log/  # host-owned operational archive checkout
```

IssueWorker publication receipts use the same private archive checkout and
host shell sync route. They are written under
`feedback/issue-packets/published/<owner>/<repository>/<number>.json`; the
stable path contains only the repository, Issue number/URL/state, operation,
responsibility and occurrence locators, source finding kind, and timestamp.
Issue/private bodies, digests, fingerprints, credentials, and generated IDs do
not enter the receipt. A publisher reads the GitHub result back first, writes
and reads back this receipt, and only then removes a pending packet. Failed or
uncertain publication retains the pending packet. The native
`runtime-log-archive-git sync` command stages this published namespace with the existing private archive
families so the host shell remains the Git publisher. The publisher injects a
resident writer and invokes `bootstrap.sh ... tool run/exec issue-sync --
--stage-publication-receipt`; its runtime/spool route is a precondition for
GitHub mutation and its sync request is consumed by the existing
host-shell private-feedback archive adapter.

Scheduled sync publishes local archive data before looking up main-branch Eval
artifacts. When the GitHub CLI or its metadata request is unavailable on the
execution host, sync reports `RUNTIME_LOG_ARCHIVE_MAIN_EVAL_STATUS=deferred`.
The next sync retries the lookup. Invalid metadata and artifacts retain their
failure status.

The receipt ToolCall keeps the AgentCanon source root (the owner of
`bootstrap.sh` and the resident image) separate from the registered product
target root taken from `checkout_identity.git_root`; the generated command uses
`<agentcanon_source_root>/bootstrap.sh ... tool run --root <target_root>
issue-sync ...`.
Online Issue reads remain on the host publisher's GitHub route; the resident
`issue-sync` entry accepts only body-free receipt preflight, stage, and
readback inputs.

The durable archive layout and its operational checkout are owned by
`agent-canon-log`; consumers should use its current branch contract rather
than hard-code a second local layout. Bootstrap eval publication passes this
checkout explicitly to the host archive adapter. The resident container sees
only the external spool and selected local artifacts and never creates an
archive clone under `$RUNTIME`.
All report manifests and snapshots use paths relative to that same explicit
archive checkout (`agent-reports/<repo-key>/...`); `$RUNTIME` holds producer
spools, staging data, and the explicitly selected local OAT diagnosis artifact.

The optional `oat-step-diagnosis` command writes its score/step-locator records
to the optional runtime-local `oat-step-diagnosis` Eval family. It stores no
trace text or model weights and is read by the existing runtime dashboard. It
does not publish the local family to the log archive.

## Operational responsibility and delivery routing

Continuous delivery and retry of produced evidence belong to the AgentCanon
runtime, not to an interactive agent or a log-analysis Skill. The existing
host scheduler owns automatic activation; the existing archive publishers own
snapshot, append, push, remote readback, and pending retention. The archive
repository remains the passive destination and policy owner.

| Observation | Responsible owner and route |
| --- | --- |
| No expected record was produced | The selected hook, runtime, or eval producer and its declared input/spool binding; do not invent events or collect unselected evals. |
| Produced evidence remains pending, or no automatic retry reaches the archive | The bootstrap host scheduler and existing archive publication adapters; trace activation to the appropriate publisher and its result. |
| Published evidence is counted incorrectly or its archive Actions fail | The existing `agent-canon-log` dashboard reader or workflow, not the delivery scheduler. |
| Source dashboard fields or analysis evidence are missing | The source dashboard owner and `agent-log-analysis`; continue supported snapshot analysis without requiring delivery or dashboard repair. |
| Archive layout, branch, migration, or retention needs maintenance | The log repository policy owner; artifact placement uses the existing writeout owner. |

The existing automatic entrypoint is `agent-canon-sync.timer` and its one-shot
service under `bootstrap/host/scheduler/systemd/user/`. Each scheduled `sync`
advances source first, then independently attempts hook-spool publication,
eval runs with explicit `sync-request.tsv` records, and the private-feedback
request in the resident state volume. A source-refresh failure does not
suppress these archive attempts. Private feedback is also attempted after
successful managed tool/exec or Codex completion. Eval's root `spool/<run-id>`
and private feedback's `runtime/spool/private-feedback` are separate producer
paths.
[Issue #1199](https://github.com/iwashita-nozomu/agent-canon/issues/1199) tracks
the implementation and evidence for connecting automatic delivery to the
existing publishers.

The engineering requirement is progress for already-produced pending evidence
without a later successful conversation or a source revision change. Reuse the
existing scheduler, spool, publisher, and readback boundaries rather than adding
a daemon, another queue/publisher, session discovery, or manual sync duties to
each task. Keep source-sync and archive-publication results independent. Source
`up_to_date`, resident health, retention success, or a local commit does not
prove delivery; only the selected publisher's remote readback does.

Network and credentials remain in the host adapter, and resident processing
remains offline. A failed or uncertain publication retains pending evidence;
repair validation uses the existing isolated spool/bare-remote and scheduler
fixtures. Live-host observation is additional evidence when available, not a
requirement to recreate a failure before recording or routing it. Explicitly
selected manual recovery remains supported, but is neither the automatic retry
mechanism nor a prerequisite for reading existing evidence.

## Collection contract

### Main-change Eval collection

Related Skill, role, workflow, and instruction-owner changes on `main` select
the existing eval unit through
[the changed-path classifier](../tools/classify_path_risk.md). The existing
Static Gates workflow uses the push's before/head range; an unavailable before
commit selects eval conservatively. Each push head and run attempt gets its
own `main-<sha>-<run>-<attempt>` identity. PR and manual validation retain their
existing unit execution route.

For a main push, that eval unit calls `bootstrap.sh ... eval collect` once in
the existing shared runtime. It uploads a dedicated
`agent-canon-main-eval-<run>-<attempt>` artifact only after successful collection.
Collection succeeds when each registered producer has one successful result,
a nonempty Markdown report in its family directory, and both stdout/stderr
logs in the exported spool. Missing reports or logs produce
`eval_collection_incomplete`, a failed collection and a nonzero exit status.
Failed and partial collections, including a bootstrap receipt when no spool
could be created, stay in the existing static-validation diagnostic artifact.
They do not enter the accumulated successful family directories.

The host scheduler's existing archive sync selects these Actions artifacts
through the configured `gh` connection. It checks the source repository,
completed push run and attempt, workflow identity, main head, artifact digest,
clean source before/after, and the collection's source and producer revisions.
It processes all qualifying artifacts rather than only the latest main head.
The existing `archive-eval` publisher then appends the original bytes and
verifies remote ref/tree/blob readback. Remotely acknowledged collections are
the deduplication index; no separate delivery cursor is maintained.

Transport staging reuses the manifest's task-state, task-log, and runtime byte
budgets; `archive.main_eval_max_members` bounds ZIP entries. Metadata reads,
download size, entry size, expansion, and total retained staging are checked
before the corresponding writes. The parser has an independent cumulative
metadata-byte budget before accepted entries are counted. Aggregate admission
accounts for the whole runtime root. Retries reuse the verified stage in place.
Cleanup is retried after remote acknowledgement, including when the Actions
artifact is no longer listed.

Collection runs in CI after the push; publication follows on the next existing
host sync. Actions retains these artifacts and diagnostic evidence for seven
days. Acquired bundles remain in the explicit runtime spool on failure and can
be replayed from their verified original ZIP even after Actions expiry. An
undelivered artifact that expires before acquisition remains a delivery failure
requiring the CI owner to rerun its source revision. A transport or publication
failure does not authorize new credentials or discard pending data.

### Collection fields and source boundary

`eval collect` runs existing producers in the shared tool container and writes
an `agent_canon.eval_collection.v1` bundle and receipt under the runtime spool.
The producer definitions, role/config surfaces, and eval manifests are part of
the image-owned AgentCanon snapshot. The registered repository is a separate
read-only observation target and does not need AgentCanon source files.
The bundle records at least:

- run and task id;
- source repository identity and source HEAD/fingerprint;
- AgentCanon commit and tool/image digest;
- eval family status and metrics;
- timestamp and `source_tree_unchanged` result.

Hook and runtime producers use the same external boundary. They append immutable
records or content-addressed files; they do not rewrite a prior result. A
producer must be able to run with its source target read-only. Intentional
source mutation is a separately authorized operation, not an artifact route.

Do not record secrets, authorization headers, SSH paths, raw embedding payloads,
or credential values in a collection, receipt, log, or report. Host adapters
record only credential mode, provider/remote digest, byte counts, exit status,
and the resulting artifact identity.

## Publication sequence

The supported user route is:

```bash
./bootstrap.sh --control-parent-root <root> \
  eval collect --root <project-root> --run-id <run-id>
./bootstrap.sh --control-parent-root <root> \
  eval sync --run-id <run-id>
```

The typed host Git adapter performs the following bounded sequence:

```text
runtime spool
  -> validate schema, owner, digest, and run identity
  -> acquire archive checkout lease
  -> clone/fetch the log repository on its owned branch
  -> append the immutable collection/report/index entry
  -> commit with no source checkout writes
  -> non-force push
  -> fetch and read back remote ref, tree, and blob digests
  -> finalize publication receipt
```

The archive publisher does not run arbitrary shell, accept an arbitrary remote,
or use an untyped upload path. Network and credential access stay in the host
adapter; the resident tool container remains `network=none`.

Publication is complete only after remote readback. A network, authentication,
branch, collision, or readback failure leaves the original spool and a typed
sync request in place. Re-run the same `eval sync --run-id <run-id>` command to
resume it. The controller reuses the request only when its bytes still identify
the same run, target, and source root; a request that differs under the same run
ID fails closed. The archive publisher deduplicates an already published run,
checks its remote blobs again, and reports `duplicate_noop` without appending a
second copy. A pending spool is not silently deleted and is not counted as
successful publication.

## Branch and retention ownership

AgentCanon must not invent or silently switch archive branches. The log
repository's branch/retention contract is read before a publication and its
branch/ref is recorded in the receipt. Existing legacy branches and imported
data remain under the log repository's policy. AgentCanon may report status and
request a typed sync, but it does not migrate, prune, rewrite, or merge archive
history as a side effect of tool execution.

## Report and eval migration

Existing tracked or ignored report files are classified before removal:

1. canonical design evidence stays in a canonical AgentCanon document;
2. runtime-generated evidence is copied to the external archive and verified by
   source SHA, archive commit, and remote blob readback;
3. only after that evidence is durable may an owning change remove the old
   generated source path.

Prepared sanitized historical bundles use the existing
`agent-canon-log-report-provenance.v1` index contract. The task-local
sanitizer supplies a prepared tree and one provenance object per run to
`tools/bin/agent-canon runtime-log-archive-git archive-agent-report --provenance <file> --publish`.
The archive owner verifies the source commit/tree listing, every source blob
hash, every prepared archive hash, redaction rule IDs/counts, and the absence
of forbidden path or credential-shaped bytes before copying. Each provenance
record links to `agent-report-snapshot.v1` through `archive_schema` and
`snapshot_schema`. A `supersession` record (also projected as `supersedes` and
`quarantines`) names the prior remote ref, commit, tree, index blob, and
snapshot, with `quarantine_status=quarantined`; the old snapshot remains
immutable and is not rewritten or deleted. Publication
readback checks the new remote ref/tree, the exact provenance index record,
and every archived blob. A validation or push failure retains the prepared
tree and source bytes for retry; this route does not delete source files.

The source tree must not regain generated `reports/agent-eval-runs/`, dashboard,
improvement-guide, hook spool, or runtime-summary outputs. CI and PR wrappers
must pass an explicit external log directory or runtime root and must assert
source cleanliness after the producer exits.

## Local bare-remote end-to-end test

The focused E2E fixture uses a local bare Git remote and verifies:

```text
collect -> spool -> clone -> append/commit -> push -> fetch/readback
  -> duplicate no-op -> conflicting-bytes failure
```

The fixture must use a task temporary directory outside the source checkout,
restore the source fingerprint before and after collection, and remove only
its own clone, refs, and temporary runtime paths. It must not run a broad
Docker/Git cleanup command.

## Status and recovery

`bootstrap status` reports resident state and its returned `receipt_path`;
`runtime-log-archive-git status` reports archive branch match, dirty keys, and
the next archive action. Neither command reports a selected eval run's remote
publication result. Capture the exact `eval sync` output: its controller JSON
includes the request status and `receipt_path`, while the archive adapter prints
`RUNTIME_LOG_ARCHIVE_EVAL_RUN_ID`, `RUNTIME_LOG_ARCHIVE_EVAL_STATUS`,
`RUNTIME_LOG_ARCHIVE_EVAL_COMMIT`, `RUNTIME_LOG_ARCHIVE_EVAL_TREE`,
`RUNTIME_LOG_ARCHIVE_EVAL_REMOTE_REF`, and `RUNTIME_LOG_ARCHIVE_EVAL_BLOBS`.
Check that exact output and receipt after retry. A held lease or an archive
branch mismatch fails closed. Resolve the owning lease or branch
explicitly, then retry the same `eval sync --run-id`; do not silently fall back
to source-local storage.

If the registered target mount is missing, the sync request and spool remain
pending. Restore the original source checkout and register it through the
existing target owner before retrying. If that checkout is unavailable, report
the target digest and `/targets/<digest>` from the request as required recovery
identity; keep the pending run intact. Remove a target registration created
only for this retry after remote readback confirms publication, and preserve
registrations that predate the retry.

Bootstrap `eval sync` supplies a repository-qualified source identity.
`archive-eval` selects that stable branch while holding the archive transaction
lock, so one shared runtime can publish sequentially for multiple registered
repositories. Branch selection still fetches first and reuses the clean/
managed-dirty reconciliation owner; foreign dirty state, an active lease,
conflicts, or failed remote readback remain fail-closed and retain the spool.
A branch mismatch outside this transaction-owned eval route still requires
explicit owner resolution.

At closeout, choose one state explicitly:

- `published`: remote ref/tree/blob readback passed;
- `pending`: spool and failure receipt retained for an authorized retry;
- `not-required`: no producer was part of the selected profile, with evidence.

Do not claim `published` from a local commit alone.

## Ownership

[Issue #841](https://github.com/iwashita-nozomu/agent-canon/issues/841) owns this
local collection, source-side-effect boundary, and publication lifecycle.
[Issue #821](https://github.com/iwashita-nozomu/agent-canon/issues/821) owns
prebuilt artifact distribution and does not own runtime archive semantics.
