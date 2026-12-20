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

```text
Host
  native agent-canon Rust CLI
  bootstrap.sh / Skills / workflow shell
  Git / GitHub / Docker / Codex adapters
            |
            | generic catalog tool run only
            v
Shared AgentCanon Tool Container (maximum one)
  Python tools / LSP / catalog-native CLI / static analysis
            |
            +-- external runtime root
            +-- allowlisted repository mounts

Project Execution Environment
  project Dockerfile / testrunner / product dependencies
```

Tool container に Docker socket、SSH agent、GitHub token、host `$HOME` を mount
しません。Host adapter は operation allowlist から選び、任意 shell を実行しません。
secret value、authorization header、credential path を stdout、receipt、eval、log に
記録しません。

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

`bootstrap/host/manifest.toml` は image、container、runtime、skill、archive lease を
一つの lifecycle record へ結合します。`agent-canon-log` の branch、retention、
legacy import policy は log repository が所有し、Bootstrap は local spool、archive
checkout lease、publication receipt だけを所有します。

```toml
[container]
name_template = "agent-canon-tools"
max_instances = 1
cpus = 2
memory_bytes = 4294967296
pids_limit = 512
max_parallel_tasks = 2
task_timeout_seconds = 1800
termination_grace_seconds = 10
task_state_quota_bytes = 1073741824
task_log_quota_bytes = 104857600
runtime_quota_bytes = 2147483648
cache_quota_bytes = 4294967296
archive_lease_quota_bytes = 2147483648
idle_stop_seconds = 3600
max_image_generations = 2
network = "none"
labels = ["io.agent-canon.runtime=shared-v1", "io.agent-canon.control-root-digest"]

[skills]
strategy = "managed-links"
target = "runtime-root/codex-home/skills"

[archive]
remote = "git@github.com:iwashita-nozomu/agent-canon-log.git"
```

`tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs` は native container controller であり、Docker を
起動・検証しません。Docker CLI/daemon の版、daemon mode、buildx、context、host
architecture、rootless/rootful、UID/GID の扱いと Docker command failure は Host shell
adapter の責務です。`bootstrap/container/image/Dockerfile` と
`bootstrap/container/lifecycle/entrypoint.sh` の container process identity と UID/GID
mapping は Host/caller の責務であり、`tests/tools/test_bootstrap_container_contract.py`
で契約化しています。AgentCanon は user 作成、`--user` 指定、UID/GID readback を行いません。
container name と label
は同じ effective UID に対する共有 runtime を1個に制限します。環境 image は
`ghcr.io/iwashita-nozomu/agent-canon:env-<key>` で選び、key は
`bootstrap/container/image/digest.sh` が Dockerfile とその
`source=` bind inputs の Git tree identity から導出します。

`bootstrap/host/manifest.toml` は current、rollback、in-use、pre-existing、gc-eligible を区別します。
target add/remove が成功すると resident state owner は同じ
`agent-canon.rollback-plan.v1` を `rollback_generation` の image identity と
target mount snapshot から更新します。従って target だけが変わった世代も
Host rollback の一つの plan で復元でき、成功後は反対方向の plan を再生成して
同一 image の世代を切り替えられます。
runtime/cache/archive は 80% high-water mark で GC を開始し、completed かつ
unpinned な task/lease/cache を LRU で削除します。active、current、rollback、
unpublished spool は削除しません。image は current/rollback の2世代、container は
1個だけです。60分 idle で container を stop し、inspect absence と保持 state を
readback します。`docker system prune` は使用せず、manifest-owned exact ID
だけを削除します。pre-existing resource は削除対象外です。

## Container Image

Build one digest-pinned Ubuntu 24.04 image per supported platform. `bootstrap/container/image/Dockerfile` runs one apt update and installs manifest dependencies in one layer, then assets/materializer and native CLI/Python provider at `/usr/local/bin`. Keep offline Rust tooling/Cargo archives and indices; install loads them into shared cache, not a project/task image, container, venv, toolchain or volume. BuildKit owns compilation cache.

Receipts bind manifest, observed Rust source, Cargo.lock and binary digest/version. Image keys cover Dockerfile, context exclusions and declared inputs; CI runs shared tools on each supported image before release. Install/sync/update select the keyed image and verify its tools. No legacy editor/post-create/GPU/Compose/workspace setup is included.

Required runtime options: `--read-only --cap-drop=ALL --security-opt=no-new-privileges --network=none --cpus=2 --memory=4g --pids-limit=512` plus tmpfs `/tmp`. Mount source read-only at `/opt/agent-canon/source`, and writable cache at `/var/lib/agent-canon/cache`. Run shipped tools from `/usr/local/bin`.

## Mount Registry And Generation Transaction

allowlist に登録した exact root だけを mount します。`agent-canondevelop` parent
root は既定登録できますが、home / workspace 全体は登録しません。

target 追加は external `lifecycle.lock` の下で次の一 transaction とします。

```text
acquire lock
  -> state = maintenance_pending / task admission closed
  -> active_task_count == 0 readback
  -> canonical realpath / symlink / mode / collision validation
  -> old generation stop / absence readback
  -> candidate generation start
  -> health check
  -> exact mount readback
  -> current-generation atomic switch
  -> state = ready / task admission open
```

task launch も同じ `lifecycle.lock` の下で generation、task id、slot を予約し、
active count を increment してから lock を離します。`maintenance_pending`、
`quiescing`、`runtime_unavailable` では新規 task admission を拒否します。
target add は admission を閉じた後に active task が0になるまで待つか、
timeout で `mount_update_blocked` を返します。pointer/container/readback が完了する
まで admission を再開しません。

old stop が失敗した場合は pointer を変更せず `old_generation_stop_failed`
で停止します。candidate が health/readback に失敗した場合は candidate を
quarantineし、記録済み old manifest から old generation を再起動します。その
readback まで pointer は old のままです。old restart も失敗した場合は
`runtime_unavailable` とし、container absence、old/candidate quarantine、pointer の
三者を receipt に固定します。atomic switch 後に old stop は行いません。
active task がある場合は `mount_update_blocked` とし、container を変更しません。
これにより、candidate と old は同時に実行中になりません。

task ごとの cwd、TMPDIR、lock、report、log、receipt を分離します。timeout は30分、
cancel は SIGTERM 後10秒で SIGKILL とし、stale process / lock を task receipt と
照合して回収します。

rootless/rootful daemon の分岐や Docker capability preflight は持ちません。
Host-only state/lock/archive/Codex home は 0700 runtime root に残し、container
へは `container-runtime/` だけを rw bind します。この exchange は sticky
01777 とし、sanitized target registry と task I/O だけを置き、credential、Git
state、control manifest は置きません。container process identity は Host/caller
環境が決めます。

## Command Compatibility And Catalog Cutover

既存 Rust first-class command は維持します。

```bash
agent-canon docs check ...
agent-canon structured-analysis ...
```

Python tool は flat executable を増やさず、次の namespace を使います。

```bash
agent-canon tool run <catalog-id> -- <args...>
```

catalog schema v2 は Python / Rust / native CLI command に対して次を型付きで持ちます。

```text
id, typed argv, runtime, execution_plane, cwd policy, env policy,
stdin/stdout/stderr policy, exit/signal policy, side_effect_policy, output_root
```

`tools/runtime/dispatch/agent-canon/src/tool_dispatch.rs` は `tool-container` と
`read-only`、`external-artifact`、`explicit-target-write` を列挙値にします。
`native` runtime は catalog が宣言した executable argv を認証済み tool
container 内で直接起動し、child argument を shell 評価しません。source mount
上の catalog argv path と registered target 上の child path は別々に解決します。
宣言された `external-runtime` output root は dispatcher が validation 後に作成します。
shell command string を dispatcher authority にしません。

catalog runtime inventory は command id、現行 entrypoint、runtime、argv、cwd、stream、
exit/signal、side-effect、output policy を typed descriptor として保持します。Dispatcher
は実行時に registered target、authenticated image/runtime、許可された environment、output
root を検証し、native command の exit と streams をそのまま caller へ返します。全
internal Python file を自動的に public catalog 化しません。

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

`tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs` は分析を read-only mount で実行します。docs / memory / materializer など
source target は read-only mount で実行します。tool output は宣言した runtime または
target output root に限定し、runtime artifact を source mutation として扱いません。

`RuntimeArtifactBoundary` は implicit output が source root 内なら拒否し、external
rootへ atomic writeします。`__pycache__`、Cargo target、SQLite、event spool、eval、
dashboard、report、tmp、cache を対象にします。archive transaction の spool/control
だけは `runtime_spool_boundary` という別 capability で、external runtime または
bootstrap が所有する正確な `<source>/.runtime` の `locks/` と `spool/` に限定して
許可します。source の
他の子、別 runtime root、symlink、`.runtime/archive/` は引き続き拒否し、archive/report
出力は明示的な external archive clone に限定します。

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
