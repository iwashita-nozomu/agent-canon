# AgentCanon Bootstrap And Tool Runtime
<!--
@dependency-start
contract design
responsibility Defines the host bootstrap, shared AgentCanon tool runtime, external artifact boundary, skill installation, eval publication, and migration contract.
upstream design ../../README.md standalone AgentCanon source entrypoint and user journey
upstream design ../runtime/runtime-log-archive.md agent-canon-log publication and append-only archive policy
upstream design ../../agents/skills/agent-canon-update.md AgentCanon source and parent integration workflow
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/environment_dependencies.rs native dependency planning and image installation logic
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs existing archive publication owner
downstream implementation ../../bootstrap.sh host bootstrap entrypoint
downstream implementation ../../bootstrap/container/image/Dockerfile shared Python, Rust, and native CLI tool image
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs resident container lifecycle and mount registry
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_boundary.rs external runtime artifact boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_dispatch.rs native catalog-namespaced typed dispatcher
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/bootstrap_runtime_native.rs bootstrap lifecycle and compatibility tests
downstream implementation ../../.github/workflows/agent-canon-native-release.yml builds and publishes native CLI archives
@dependency-end
-->

この文書は `iwashita-nozomu/agent-canon#841` の実装正本です。
`iwashita-nozomu/agent-canon#821` は prebuilt artifact の build / distribution
だけを所有し、この文書は local bootstrap、tool runtime、skill、eval、cleanup を
所有します。Template の source-free 化は下流の別 PR とし、AgentCanon merge 後に
実施します。

## Reader Map

Use this for bootstrap distribution, runtime ownership, mounts, generations and host capability boundaries; [operator guide](../runtime/bootstrap-runtime.md) owns execution and recovery steps.

## Native CLI Distribution

Public native commands ship in per-OS/architecture zip/tar.gz with executable, LICENSE, source/toolchain provenance and archive/resource checksums. Basic native commands run without checkout, user Cargo or Docker. `tools/bin/agent-canon` uses `AGENT_CANON_NATIVE_BIN` or crate `target/{release,debug}` without auto-building. Catalog `tool run` and external programs retain their declared runtime. The optional Python 3.10+ feedback adapter under `share/agent-canon` handles private spool I/O; publication stays with the shared runtime owner.

## Responsibility Boundary

Host owns native CLI, bootstrap, Git/GitHub/Docker/Codex adapters and the operation allowlist. The single shared tool container runs catalog dispatch against allowlisted targets and external runtime, never product execution. Product images, dependencies and tests stay with the project. No Docker socket, SSH agent, token or host home mounts; no arbitrary Host shell; no secrets, auth headers or credential paths in stdout, receipts, Eval or logs.

## Runtime And Cache Roots

`--control-parent-root` selects one installation control root (not cwd or project root). Its ignored `.runtime/` is the only bootstrap-owned, rebuildable runtime state; host does not accept a separate runtime override. Keep evaluation/report/SQLite/log/analysis output in declared external runtime, with no source, `$HOME/.local` or `$HOME/.cache` fallback. The private log clone is `<install-root-parent>/agent-canon-log`. Projects share `mounts.toml`, container ID and image digest; existing Docker owner at another root returns `shared_runtime_owned_elsewhere`, not a second instance.

| Runtime surface | Role |
| --- | --- |
| `current-generation`, `rollback-generation`, `lifecycle.lock`, `mounts.toml` | Host generation/admission state |
| `codex-home/`, `spool/`, `cache/{cargo,pycache,tool-metadata}/` | Tool state, archive queue, reinstallable caches |
| `tasks/<task-id>/{tmp,locks,reports,logs,receipts}` | Scoped work |
| `container-runtime/` | Sticky 01777 exchange, no credentials/control state |
| `source-sync/source-sync.json` | Host-written, resident read-only |

Bootstrap alone manages these fixed paths. `runtime_boundary.rs` rejects source-local artifacts; analysis is read-only, telemetry external, and tool mutation needs explicit target capability.

## Top-Level Bootstrap

The native CLI bypasses `bootstrap.sh`; [operator routes](../runtime/bootstrap-runtime.md#one-command-family) use installed absolute bootstrap, explicit install/control root and registered target, not cwd. Host Docker/Git adapters launch the resident controller through `docker exec`; Docker absence is typed `runtime_unavailable`, never a host Python/Cargo fallback.

Install/update/status create or read back verified image/resident state. Sync holds `replacement.lock` once, fetches `origin main`, resets installed `main` with `checkout --force -B main FETCH_HEAD`, selects source-sync/env-key state and changes owned resident, links or timer only if needed. GC dry-run does no setup/chmod; real GC under the lock deletes only stale owned exact IDs/references and joins Host and resident GC in the receipt.

The resident emits a strict `mounts.tsv` allowlist; Host validates scope and destination before replacement. Target removal commits the registry first, replaces the owned resident, and succeeds only if both registry and mount set equal `T - {d}`. Report an unregistered digest before requiring a nonexistent mount. Replacement failure remains nonzero and uses the existing recovery path, without altering any foreign resident. [Target regressions](../../tests/bootstrap/test_target_remove.py) exercise the contract, not live Docker acceptance.

## Bootstrap Manifest

[`bootstrap/host/manifest.toml`](../../bootstrap/host/manifest.toml) owns image, process/task limits, quota, link placement and archive lease. It distinguishes current/rollback/in-use/pre-existing/gc-eligible; archive policy belongs to `agent-canon-log`, bootstrap only owns local spool, lease and receipt.

Host owns Docker CLI/daemon/context/buildx, mode/architecture, UID/GID and failures; the Rust controller neither starts nor validates Docker, creates users or chooses caller identity. The host image key binds Dockerfile and `source=` inputs by [Git tree identity](../../bootstrap/container/image/digest.sh); name/labels prevent a second shared resident for the effective UID. [Container tests](../../tests/tools/test_bootstrap_container_contract.py) exercise these ownership boundaries.

Successful target add/remove rebuilds `agent-canon.rollback-plan.v1` from rollback image + mount snapshot; successful rollback produces the reverse plan, even for target-only changes on the same image. GC at 80% high water deletes only completed unpinned owned LRU task/lease/cache exact IDs, not active/current/rollback/pre-existing/unpublished spool; never `docker system prune`. Keep two image generations and one resident; after manifest idle timeout stop, confirm absence and retain state.

## Container Image

Build one digest-pinned Ubuntu 24.04 image per supported platform. `bootstrap/container/image/Dockerfile` runs one apt update and installs manifest dependencies in one layer, then assets/materializer and native CLI/Python provider at `/usr/local/bin`. Keep offline Rust tooling/Cargo archives and indices; install loads them into shared cache, not a project/task image, container, venv, toolchain or volume. BuildKit owns compilation cache.

Receipts bind manifest, observed Rust source, Cargo.lock and binary digest/version. Image keys cover Dockerfile, context exclusions and declared inputs; CI runs shared tools on each supported image before release. Install/sync/update select the keyed image and verify its tools. No legacy editor/post-create/GPU/Compose/workspace setup is included.

Required runtime options: `--read-only --cap-drop=ALL --security-opt=no-new-privileges --network=none --cpus=2 --memory=4g --pids-limit=512` plus tmpfs `/tmp`. Mount source read-only at `/opt/agent-canon/source`, and writable cache at `/var/lib/agent-canon/cache`. Run shipped tools from `/usr/local/bin`.

## Mount Registry And Generation Transaction

Mount exact registered roots only (permitted default `agent-canondevelop`, never all home/workspace). Under external `lifecycle.lock`, enter `maintenance_pending`, close admission, read back zero active tasks, validate realpath/symlink/mode/collisions, stop old and verify absence, start and check candidate health/exact mounts, atomically switch `current-generation`, then reopen as ready. Task launch reserves generation/task ID/slot and increments active count under the same lock; no admission in `maintenance_pending`, `quiescing` or `runtime_unavailable`. Active tasks wait within limit or return `mount_update_blocked` without container change.

Old-stop failure returns `old_generation_stop_failed` without pointer switch. On candidate failure quarantine it, restart recorded old manifest, read it back before admission, and keep old pointer. If restart fails, return `runtime_unavailable` with absence/quarantine/pointer recorded. Old and candidate never run together. Separate per-task cwd/tmp/locks/reports/logs/receipts; 30-min timeout and 10-s SIGTERM→SIGKILL grace; reclaim stale processes/locks against receipt.

No rootless/rootful fork or Docker preflight. Host state/lock/archive/Codex home remain in 0700 runtime root; only sticky 01777 `container-runtime/` is rw in resident, with sanitized registry/task I/O and no credentials, Git state or control manifest. Host/caller owns process identity.

## Command Compatibility And Catalog Cutover

既存 Rust first-class command は維持します。

```bash
agent-canon docs check ...
agent-canon structured-analysis ...
```

Python tool は flat executable を増やさず、次の namespace を使います。

External tools use `agent-canon tool run <catalog-id> -- <args...>`, not independent flat executables. Catalog v2 owns `id, typed argv, runtime, execution_plane, cwd policy, env policy, stdin/stdout/stderr policy, exit/signal policy, side_effect_policy, output_root`. Dispatcher resolves source argv separately from registered-target child paths and validates target, authenticated runtime/image, environment and output root. Execute native argv directly, never shell-evaluate it; return actual streams/status. `tool-container` supports `read-only`, `external-artifact`, `explicit-target-write`; create a declared `external-runtime` root only after validation. No automatic catalog entries for internal Python.

## Shell/Container Adapter Registry

Bootstrap v1 の Host adapter operation は次の enum だけです。

```text
docker.image.ensure
docker.image.inspect
docker.image.remove-owned
docker.container.create
docker.container.start
docker.container.stop
docker.container.remove-owned
docker.container.inspect
git.target.head
git.target.status
git.archive.clone
git.archive.fetch
git.archive.commit
git.archive.push
git.archive.readback
embedding.https.request
```

Issue/PR/comment など GitHub 操作は Bootstrap の authority に含めず、Host workflow
の GitHub owner が実行します。上記の Docker/Git 操作は Host shell が実行し、
`tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs` は Docker argv を発行しません。Host
entrypoint は `agent-canon bootstrap-runtime` を resident container の `docker exec` で起動し、
shell fragment ではなく固定された Docker argv と exact path を扱います。
receipt は operation、digest、byte count、exitだけを
保存し、secret、header、raw embedding payload を保存しません。
redaction test に canary secret を渡し、stdout/stderr/receipt/eval/spool の byte scan で
非流出を `tools/runtime/dispatch/agent-canon/tests/bootstrap_runtime_native.rs` で確認します。

resident container は `network=none` を維持します。local embedding は container
内で実行し、remote embedding は `embedding.https.request` だけを使います。
呼び出しは `AGENT_CANON_EMBEDDING_ALLOWED_ENDPOINTS` の明示許可を必須とし、allowlisted HTTPS
endpoint/provider/model、data-egress purpose、source content digest、item/byte count を
receipt に残します。endpoint への raw `curl`、arbitrary URL、redirect、container
network は許可しません。

container/Host 間は runtime root 内の task-scoped request/response directory を使い、
schema、owner UID、mode 0600、nonce、deadline、request digest を照合します。
`embedding.rs` の remote-provider raw `curl` は request envelope 書込みと
response digest readback へ置換し、Host adapter が HTTPS を実行します。
stale/replayed/mismatched response は受理しません。

## Mutation Capability

Analysis runs with source read-only; explicit target writes need their own capability. `RuntimeArtifactBoundary` atomically publishes to authorized external/declared roots and refuses implicit source-local output. Only `runtime_spool_boundary` admits archive transaction locks/spool in approved external runtime or the exact bootstrap-owned `<source>/.runtime/{locks,spool}`. Other source children, other roots, symlinks and `.runtime/archive/` stay denied; archive/report output targets the explicit external archive clone.

## Skill Installation

Isolated `codex prepare` does not edit global `$CODEX_HOME`: runtime `codex-home/` gets verified manifest links for skills/agents/hooks/config. Host links target the live install checkout, while resident validates canonical image source. The project-launcher uses this isolated home for that process; it does not materialize template `.codex`, symlinks or vendored source or require starting Codex from the AgentCanon clone.

Host install/update with explicit `$HOME` manages the configured Skill projections and individual agent/config files. See [runtime operations](../runtime/bootstrap-runtime.md) for the current placement and migration/uninstall behavior. Preserve unrelated hooks, auth, sessions, history, cache, plugins, rules, MCP, TUI/trust, other links and regular paths. Normal Git updates need no relinking. Report that existing sessions are not refreshed automatically and verify the selected surfaces in a new session. Project `AGENTS.md` remains project-owned.

## Eval Collection And agent-canon-log

Use existing producers and `runtime-log-archive-git`, not a second publisher. `eval collect` in the tool container writes external `agent_canon.eval_collection.v1` with run/task IDs, source repo/HEAD, AgentCanon revision/tool digest, family status, metrics, timestamp and `source_tree_unchanged`.

`eval sync` verifies collection and generation in resident and writes body-free external spool TSV. Only Host resolves the mount and runs the credentialed archive owner once; resident has no network, credentials or archive checkout. Preserve spool and failure receipt when offline. After non-force push require remote-ref/tree/blob digest readback. Successful `exec` uses the same Host handoff for private feedback. Use the existing bare-remote test for collect→spool→commit→push→fetch/readback, duplicate no-op and conflict.

Bootstrap sync adds no candidate checkout, second lock, local build or Git rollback. Image failure leaves the old resident running; failed resident update does not roll Git back, and uses only resident-owner rollback.

## Tracked Reports Migration

Classify tracked `reports/` as generated output, durable evidence or canonical source. Archive runtime output only after every writer uses external storage; read back SHA-256, archive commit and remote blob before deleting in a separate change. Keep design evidence as canonical source or immutable archive locator. On failure retain source and spool.

## Implementation Write Set

The [original plan](https://github.com/iwashita-nozomu/agent-canon/blob/8b81764fe0b926cba10c2bfa8a657b0445402fa4/documents/design/agent-canon-bootstrap-tool-runtime.md#implementation-write-set) is history; current boundaries are in the dependency header and owner sections.

## Validation

Verify shared generation across projects, task vs target-change contention, zero tasks before changing target, new-generation liveness, preserved stop state, source unchanged, archive readback and only owned cleanup. Existing native runtime, container contract and log archive tests own those checks.

## Reviewer Finding Closure

Design and implementation findings are tracked in repository-qualified
`iwashita-nozomu/agent-canon#841`; validation rechecks only evidence invalidated by the current diff.
