<!--
@dependency-start
contract agent-runtime
responsibility Describes the standalone AgentCanon bootstrap and shared tool-runtime user contract.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime design
upstream implementation ../../bootstrap.sh Host entrypoint
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs lifecycle owner
downstream design runtime-profiles-and-check-matrix.md validation profiles
downstream design runtime-log-archive.md archive publication
@dependency-end
-->

# Standalone Bootstrap And Shared Tool Runtime

The source checkout supplies host Bash/Git/Docker bootstrap; one offline, bounded resident supplies shared tools for explicitly registered targets. Project product/test containers, GPU, CI and arbitrary host commands remain outside this runtime. Env image identity is the Dockerfile plus its `source=` inputs' Git tree identity, not checkout path or commit. The published Ubuntu 24.04 OCI image includes the native CLI/provider, Python, Rust/LSP, eval configuration and offline Cargo archives/index (not build products or unpacked crate sources). CI verifies both architectures; PRs do not publish. Builds reuse available main image layers and embed cache metadata.

## Host/container activation boundary

Host shell owns Docker, source Git, systemd and credentials. The controller runs via `docker exec`, not host Python or Docker RPC. The host validates the controller's strict `mounts.tsv` before create; mounts are exact targets with read-only Git metadata, plus read-only installed source at `/opt/agent-canon/source`, source-sync telemetry and credential-free state. No Docker socket, host home, Git credentials or network access enters the resident. For source refresh and replacement see [the source transition](#install-source-transition).

## One command family

Use the [installed source entrypoint](../../README.md#quick-install) and explicit `--control-parent-root`; invocation cwd and topic checkout do not select runtime state. The native release archive supplies the CLI, and the installed checkout supplies `bootstrap.sh` and its catalog. A topic bootstrap is only for validating lifecycle-source changes. The effective root is `<control-root>/.runtime/`; use the install's sibling `agent-canon-log` for the archive. No implicit home/cache/local fallback. Different source checkouts under one control root reuse its resident and volume.

| Need | Operation |
| --- | --- |
| Reconstruct, reconcile local source, refresh remote source | `install`, `update`, `sync --install-root <install-root>` |
| Activate or diagnose | `start`, `status` |
| Register exact checkout | `target add --root <project-root> --mode read-only` |

| Archive selected eval | `eval collect`, `eval sync` |
| Manage scheduler | `scheduler enable`, `scheduler disable`, `scheduler status` |
| Retire or recover | `stop`, `rollback`, `gc [--dry-run]`, `uninstall` |

Only explicit read-only targets are supported; use native diff/output and host Git publication for authoring. Linked worktrees bind their common Git directory read-only at its original path. Outputs/build directories stay checkout-local or in an explicitly named run-specific external mount; shared data/cache writes require parent-owned scope and concurrency coordination. Target selection is automatic; project `--skip-build` changes only build reuse.

Ordinary `install` and `update` distribute native skills and roles on the host. Explicit archive `start` provisions the retained legacy archive environment when needed; the named volume retains receipts, spool, archive and cache. Failed archive activation removes the failed container; retry explicit start. `update` and `target add` may prune only syntactically valid derived entries with missing, nondirectory or symlink hosts. Identical target+resident gives an unchanged receipt. Explicit archive commands fail for a missing registered target rather than prune it. Keep typed receipts under the runtime root.

Before create, the host exclusively publishes `.runtime/source-sync/source-sync.json`; its directory is read-only at `/var/lib/agent-canon/source-sync`, not in `container-state`. Schema `agent-canon.source-sync.v1` requires `status`, `code`, `updated_at`, `source_root`, `remote`, `remote_url`, `branch`, `source_head`, `source_tree`; `failure` is present only for failure. Invalid/legacy values are unavailable until the next atomic host transition.

### Install source transition

Host `update` and `sync` run `git -C <install-root> fetch origin main` then `git -C <install-root> checkout --force -B main FETCH_HEAD`. Git/network errors are the source failure; HEAD/tree are telemetry. Publish source state before image selection, and never roll back the source checkout for a later resident, image, link, or systemd failure.

For a home control root with the linked CLI in the managed `~/.local/share/agent-canon/native/` layout, every sync (including the 15-minute timer when source is current) checks the latest stable native release for the installed target. It downloads via host curl, verifies tag/provenance/archive with the current CLI, executes the candidate before atomically switching the link, and retains prior versions. Report native adoption, source/runtime update and archive delivery separately.

Sync updates source, native distribution and existing archive records without starting or replacing a resident. It can drain existing archive work if an explicitly selected archive runtime is already running. Foreign resources remain out of scope.

## What is installed and where

Explicit archive image operations adopt an exact local image ID, otherwise pull the published `:env-<key>` and fall back to a local build; `--local-build` skips that pull. Docker selects amd64/arm64 automatically. Image preparation failure preserves the existing resident. A pre-existing unowned image is not overwritten or uninstalled.

### Resident storage and identity

The named state volume mounts at `/var/lib/agent-canon`; resident runs as caller UID:GID, volume helpers as `0:0`. The host keeps image/lock in `host-state/`, mount registry/global links in `container-state/`, and telemetry in `source-sync/`. After install/update/rollback readback, atomically store `Config.Image` and immutable `Image` ID from the same observation in `host-state/active-image.tsv`. Explicit archive lifecycle operations consume this state; only explicit archive image operations select candidate tags. Rollback may store the exact ID used; main/latest are not identity.

`update` never touches Git state. On preparation/activation failure, restore the previous v2 generation, container and image. After successful replacement, retire only the old image's exact control-bound rollback tag and unique matching env tag, env first; a different tag, any referencing container, inventory error or removal failure prevents removal and leaves retry. To recover an older env run update from its Git revision. Registry images are untouched.

Under [manifest limits](../../bootstrap/host/manifest.toml): one resident, two admitted tasks/CPUs, 4 GiB, 512 PIDs, 30-minute timeout plus 10-second grace, network off, read-only root, all capabilities dropped, `no-new-privileges` and writable `/tmp` tmpfs. Apply runtime, task, cache and lease quotas before GC.

On Linux/WSL with systemd user support install enables one-shot `agent-canon-sync.timer`; scheduler controls it and uninstall removes it. Without that support, macOS and native Windows are one-shot-only, with no cron/daemon/webhook/linger substitute. macOS needs Bash 5, `flock`, and GNU coreutils when export uses GNU realpath. Use the same PATH and shell for `gc --dry-run`.

Home install/update applies [managed Codex links](../../README.md#source-and-artifact-boundary) and [global-link ownership](../../CONTAINER_OPERATIONS.md#operating-boundary), not project hooks, login/runtime data, plugins, rules, MCP, unrelated TUI or trust choices. Foreign entries are preserved (or warned); no scan of `~/.codex/skills/.system` or legacy farms. Codex home and session execution are user-owned. Git updates those files in place, and a new Codex session uses them. Uninstall removes only owned links and restores regular personal config. For external Skills use the [target Codex route](../../agents/skills/README.md#external-skill-installation-and-updates).

The image includes RTK. Home install/update uses a free `~/.local/bin` path (verified image binary on Linux, official installer on macOS), generates the hook in a temporary home seeded with existing hooks, then installs the resulting hooks file. For the default Codex home it records standard RTK Bash trust and history workspace-write root only within that integration, preserving disabled hooks and conflicting trust settings. RTK and its settings survive AgentCanon uninstall.

Optional Open Code Review uses the Codex shell default `OCR_NO_UPDATE=1`; when installed, bootstrap reports its version and host Git.
The shared image configures OfficeCLI without automatic installs, updates or background document sessions.

Native Codex invokes `agent-canon codex-hook` directly. No hook starts a resident or registers a project target. Passive telemetry uses an explicitly configured authorized sink.

## Targets, generations, and failure recovery

Under `lifecycle.lock`: close admission, drain tasks, validate realpath/mode/collisions, stop old resident and verify absence, start candidate and verify health/mounts, switch `current-generation` atomically, reopen admission. Never intentionally run both containers. Active tasks return `mount_update_blocked`; verification failure quarantines the candidate. Failure to restore the prior resident returns `runtime_unavailable`, with pointer, quarantine and absence evidence intact. `rollback` requires zero active tasks and restores verified target registration on the same image. Use `status` first to inspect generation, mounts, limits and receipt after a relevant failure, not before ordinary work.

### Installation diagnostics

Image `verify-tools` exercises the dependency manifest and a Markdown/KaTeX example; CI uses the same offline, empty-cache activation for both architectures. Docker health/profile metadata warnings, Codex link collisions and failed optional projection/rollback cleanup are not standalone controller errors. Filesystem permissions, manifest task limits and Docker ownership remain separate; the failed operation's Docker, tool-verification or controller error is retained.

`stop` removes only the owned container; state/spool stay. `gc --dry-run` reads ownership without changing the runtime; actual GC takes the replacement lock and reports controller receipts. Keep the live resident, active/rollback image IDs and kept-container images; GC only exact control-labelled owned IDs/tags and eligible completed unpinned state. No prefix matching or system prune. `uninstall` requires zero active tasks, removes owned resources and links only, and retains external state/owner receipts for absence readback. Keep pending spools and their cache.

## Tool routes and compatibility

Use native format/test routes for AgentCanon source and the [shared Markdown execution route](../design/formatting.md#markdown-execution). For typed Rust and catalog/Python routes follow the [tool guide](../tools/README.md#public-command-routes); no flat Python executables, unknown IDs, shell strings or implicit public status. Project verification remains project-owned.

## Evaluation and archive route

Use the [collection and publication contract](runtime-log-archive.md#collection-contract). The observed target must not copy AgentCanon source/config/eval files. Collection exports precreated log/output trees even after producer failure, preserving its original error. An external lease, not a vendor clone or symlink, holds archive checkout data; eval root spool and private-feedback resident spool are separate. Keep all outputs and secret-bearing data out of source and receipts.

## Cleanup and user movement

Install once per control root. Start Codex and project commands directly.

Reuse the same runtime under the authorized root; isolate tasks with distinct IDs, task paths and locks rather than more containers. For explicitly authorized deletion, stop, resolve pending archive delivery, GC and uninstall, then verify archive readback and owned-resource absence. Do not delete a runtime with pending spool, rollback or archive leases. For a parent project use its ignored development clone, not a vendored or test-mount arrangement.

## Related owners

- [Bootstrap design](../design/agent-canon-bootstrap-tool-runtime.md) owns the implementation contract.
- [Runtime log archive](runtime-log-archive.md) owns archive publication and readback.
- [Runtime profiles and checks](runtime-profiles-and-check-matrix.md) selects validation by changed surface.
- [AgentCanon update skill](../../agents/skills/agent-canon-update.md) owns source/update workflow.
- [Issue #841](https://github.com/iwashita-nozomu/agent-canon/issues/841) owns local bootstrap/runtime lifecycle.
- [Issue #821](https://github.com/iwashita-nozomu/agent-canon/issues/821) owns prebuilt artifact distribution; it is not the local lifecycle owner.

## 残存するアーカイブ専用環境

通常の配布・更新・Codex 起動・プロジェクト実行はホストまたはプロジェクト自身で完結します。残るコンテナは旧アーカイブの証跡を壊さずに移行するためだけです。廃止するには次の境界を置き換えます。

- `bootstrap_runtime::eval_collect` の collection schema は image digest、producer matrix、source の不変性を記録し、`runtime-log-archive-git archive-eval` が検証する。既存の native role evaluator と標準 CI の artifact 生成へ移し、native collection の証跡を明示して旧記録を保存する。
- `issue-sync` の private receipt writer と private-feedback の spool は旧 named volume からホストへ export する契約を持つ。直接の外部 runtime spool と既存 archive publisher に移し、公開前の receipt preflight と保存済みの証跡を保持する。
- 上記移行後、resident controller、Docker image/lifecycle、target registration、volume copy と専用 image CI は不要。native release の Rust toolchain 指定は標準の toolchain 設定へ移す。

宿主側の通常の実行経路にこれらを再導入しません。
