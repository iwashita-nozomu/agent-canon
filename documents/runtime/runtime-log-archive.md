<!--
@dependency-start
contract agent-runtime
responsibility Defines external AgentCanon hook, eval, runtime-summary, and report archive publication.
upstream design bootstrap-runtime.md shared runtime boundary
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs external path resolver
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs canonical native archive publisher
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs eval completeness gate
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_runtime_summary.rs exports bounded Codex runtime summaries
downstream design runtime-log-archive-migration.md archive migration route
@dependency-end
-->

# Runtime Log Archive

Runtime evidence belongs outside the source and parent checkout. The only source-local transaction exception is the bootstrap-owned exact `.runtime/` spool boundary: `locks/` and `spool/` descendants only, not another runtime path, symlink, or `.runtime/archive/`. Archive/report output uses explicit external `context.archive_root`. [agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log) owns branch, append-only layout, retention and legacy imports; AgentCanon owns the spool, lease, typed request, publication receipt and readback.

## Reader map and paths

`<control-root>/.runtime/` owns pending `spool/<run-id>/`, host staging in `container-state/spool/`, task evidence in `tasks/<task-id>/`, and managed `codex-home/`. The operational archive is the private sibling `<install-root-parent>/agent-canon-log`, leased to host publication and never cloned by the resident. Resolve paths with [eval_archive_paths.rs](../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs); report manifests/snapshots are relative to that explicitly supplied checkout (`agent-reports/<repo-key>/...`). Legacy OAT diagnoses stay local and optional; `historical-skill-usage-read --path <file>` reports accepted, malformed and ignored historic records. See [bounded runtime-summary export](../tools/codex_runtime_summary.md) for another producer.

IssueWorker requires an isolated spool route before mutating GitHub. It uses the installed source's `bootstrap.sh` with the distinct registered `checkout_identity.git_root` and `issue-sync --stage-publication-receipt`; resident entry accepts only body-free preflight/stage/readback, while host handles online Issue reads. Read back GitHub before writing then reading `feedback/issue-packets/published/<owner>/<repository>/<number>.json`. The receipt contains only repository, Issue number/URL/state, operation, responsibility/occurrence locator, finding kind and timestamp; no body, fingerprint/digest, generated ID or credential. Then clear only the acknowledged packet. Native archive sync stages that namespace via the private-feedback host adapter; uncertainty retains the packet.

## Operational responsibility and delivery routing

Missing records belong to the selected producer/input; pending delivery to the host scheduler or publisher; published evidence miscount to the archive reader/Actions; missing dashboard fields to the source dashboard and `agent-log-analysis`; layout/branch/retention to the archive owner. Do not invent events, collect unselected evals or make dashboard repair a prerequisite for supported analysis.

The existing `agent-canon-sync.timer` invokes source refresh then separately attempts hook spool, explicit eval `sync-request.tsv`, and private-feedback delivery even when source refresh fails. Private feedback also attempts publication after successful managed execution. Its resident `runtime/spool/private-feedback` is separate from the eval root `spool/<run-id>`. Local evidence goes before main-branch Eval artifacts. Missing GH CLI/metadata request gives `RUNTIME_LOG_ARCHIVE_MAIN_EVAL_STATUS=deferred` and retries next sync; invalid metadata/artifacts remain failures. No new daemon, queue, per-session discovery, manual sync duty or credential route. See [#1199](https://github.com/iwashita-nozomu/agent-canon/issues/1199) for automatic-delivery evidence.

Only remote readback proves publication; source freshness, resident health, a local commit and retention success do not. Use isolated spool/bare-remote and scheduler fixtures for repair; don't require recreating live failures to diagnose or read existing evidence.

## Collection contract

Collect writes only to the external spool as described below.

### Main-change Eval collection

One main push attempt (`main-<sha>-<run>-<attempt>`) calls `bootstrap.sh ... eval collect` for the Codex role report. All registered producers must succeed and include a nonempty family Markdown report and both stdout/stderr logs for upload as `agent-canon-main-eval-<run>-<attempt>`. Missing output returns nonzero `eval_collection_incomplete`; available diagnostics go to a separate artifact and never count as successful accumulated evidence. Existing workflow-selection reports remain readable.

Host sync selects all qualifying completed push run attempts (not just latest), validates repository/workflow/main HEAD, artifact digest, source cleanliness and collection/producer revisions. It appends the original bytes via `archive-eval` and deduplicates against remotely acknowledged collections, not a second cursor.

Admit transport using manifest task/log/runtime byte budgets plus `archive.main_eval_max_members`, independent cumulative metadata budget, and root-wide retained staging. Check metadata/download/entry/expanded sizes before writes. Reuse verified stage on retry and clean only after remote acknowledgement, even if Actions no longer lists it. Actions retains collection/error artifacts seven days; verified local ZIPs remain replayable. Expiry before acquisition needs the CI owner's rerun of that source revision, not more credentials or disposal of pending artifacts.

### Collection fields and source boundary

`agent_canon.eval_collection.v1` binds run/task, repository identity and HEAD/fingerprint, AgentCanon commit and tool/image digest, timestamp, per-family status/metrics and `source_tree_unchanged`. Image-owned producers, roles/config and manifests work with a separate read-only target that need not carry AgentCanon source. Hook/runtime producers append immutable or content-addressed evidence; intentional source mutation requires separate authority. Never record secrets, auth headers, SSH paths, credential values or raw embeddings. Host records only credential mode, provider/remote digest, byte counts, exit status and artifact identity.

## Publication sequence

Run `./bootstrap.sh --control-parent-root <root> eval collect --root <project-root> --run-id <run-id>`, then `eval sync --run-id <run-id>` with the same bootstrap/root. The typed host adapter validates source/target/run schema and digest, leases the owned branch, clones/fetches, appends immutable evidence, commits without source writes, pushes without force, verifies remote ref/tree/blob and finalizes its receipt. No arbitrary remote, shell or untyped upload; the resident remains offline.

On failure retain spool and typed request, retry the same run. Changed request bytes under the same ID fail closed; an already-published run verifies the original blobs and returns `duplicate_noop`. Do not count or delete a pending spool as success.

## Branch and retention ownership

Read the archive owner's branch/retention contract before publication and record branch/ref in the receipt. A tool run cannot silently migrate, prune, rewrite or merge archive history.

## Report and eval migration

Keep design evidence in its canonical document. Remove generated source artifacts only in the owning change, after external archive source SHA, commit and remote blob verification. CI passes an explicit external directory/root and verifies source unchanged; no old reports/dashboard/guide/hook/runtime-summary paths return under source.

`runtime-log-archive-git archive-agent-report --provenance <file> --publish` takes a sanitized prepared tree and per-run `agent-canon-log-report-provenance.v1` record. Check source commit/tree/blob hashes, prepared hashes, redaction rule IDs/counts and absence of forbidden paths/credential-shaped bytes. Records link `agent-report-snapshot.v1` via `archive_schema` and `snapshot_schema`. Supersession identifies previous remote ref, commit, tree, index blob and snapshot (also `supersedes` / `quarantines`, status `quarantined`); old snapshots remain immutable. Read back new remote ref/tree/index and each blob. Failure retains prepared tree and source bytes; the publisher never deletes them. See [legacy log cleanup](runtime-log-archive-migration.md#required-future-migration-steps).

## Local bare-remote end-to-end test

Use an isolated local bare remote and task files outside source. Verify collect, spool, clone, append/commit, push, remote readback, duplicate no-op, and conflicting-byte failure. Compare source fingerprints; remove only test-owned resources.

## Status and recovery

`bootstrap status` reports resident/receipt; `runtime-log-archive-git status` gives branch match, dirty keys and next archive action. For a particular run retain `eval sync` controller JSON and receipt plus archive output `RUNTIME_LOG_ARCHIVE_EVAL_{RUN_ID,STATUS,COMMIT,TREE,REMOTE_REF,BLOBS}`. Resolve held lease or mismatched branch with its owner before retrying; never fall back to source paths.

If the target mount disappeared, preserve request/spool and restore/register the original checkout. If unavailable, report its digest and `/targets/<digest>`. Release only a temporary retry registration, after verified remote delivery. Under bootstrap repository-qualified `archive-eval`, fetch/select the stable branch under the archive lock with existing clean/managed-dirty reconciliation; foreign dirty state, held lease, conflicts or failed readback retain pending evidence. A branch mismatch outside that owned route requires explicit resolution.

Close out as `published` (remote ref/tree/blob verified), `pending` (spool and failure receipt retained), or `not-required` (selected profile had no producer, with evidence).

## Ownership

See [bootstrap issue ownership](bootstrap-runtime.md#related-owners); runtime collection/side effects/publication belong to #841, not distribution issue #821.
