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

`agent-canon` is a source repository and a reusable tool runtime. It is not a
project dependency directory. The supported user path is a host bootstrap
which adopts one shared, bounded tool container from the published
multi-architecture GHCR image and then
launches tools against explicitly registered targets.

The native `bootstrap-runtime` controller runs inside the Unix resident. Host
installations invoke it through the existing bootstrap/Docker route.

The bootstrap owns only shell/Docker/Git adapters. The shared toolresident owns
Python, Rust, and language-server tools and is distinct from every project
product/test/development container. Project builds, product tests, GPU access,
GitHub actions, and arbitrary host commands remain owned by the project or
host workflow. No project-specific AgentCanon image, container, virtualenv,
Cargo toolchain, volume, or source checkout is created; project image/layer
reuse remains a project-owned decision.

The published artifact is one digest-pinned Ubuntu 24.04 output image. Its
stable tag is `ghcr.io/iwashita-nozomu/agent-canon:env-<key>`, where the shared
shell key owner hashes the Dockerfile and its `source=` bind inputs by
repository-relative Git tree identity. The key is independent of checkout
path and source commit ID. CI builds both architectures only when that tag is
absent; pull requests build for verification without publishing. The key
covers the mounted tool sources and build inputs. Updates outside those inputs
reuse the current image. CI imports available layers from the published main
image and embeds cache metadata in the new image.

The image builds `agent-canon` and `agent-canon-python-provider` and installs both
on `PATH`. The offline Cargo seed contains crate archives and the registry index.
Build products and unpacked registry sources stay outside the final image.

## Host/container activation boundary

`bootstrap.sh` and `bootstrap/host/lifecycle/entrypoint.sh` are executable by a host that
has Docker and Git but no Python package environment. They never import or
execute AgentCanon Python directly. Lifecycle and tool operations first select
the env-key image, create/start exactly one resident container with
`--network none`, mount the source checkout read-only at
`/opt/agent-canon/source`, and invoke the image's tools through `docker exec`.

The controller never issues Docker operations. The host shell owns the fixed
Docker lifecycle transaction and invokes the controller only after the
resident is healthy. Target sources are exported by the controller as a strict
`mounts.tsv` manifest and are validated by the shell before each create. Each
target row names the exact selected checkout/worktree root, with Git metadata
read-only. No Docker socket, host `$HOME`, Git credentials, or network
capability is mounted into the resident. The
credential-free `container-state` subtree is the only runtime state mount;
host-only Docker config and archive credentials remain outside it. Systemd
units and source synchronization remain host shell/Git operations. Sync fetches
`origin/main` and force-checks out local `main` at `FETCH_HEAD`, publishes the
source state, then selects the env-key image and replaces the
resident only when the environment or required mounts changed. Source advancement is never rolled back when a later image, resident,
link, or systemd phase fails. Product code verification remains in the
project's own Docker test runner.

## One command family

For a first shared-runtime installation, the host needs Bash, Git, and a running
Docker daemon. Clone the published source into an unused absolute install path:

```bash
INSTALL_ROOT=<absolute-installed-agent-canon-root>
git clone https://github.com/iwashita-nozomu/agent-canon.git "$INSTALL_ROOT"
```

An existing installation uses its current source checkout. The native release
archive supplies the Rust CLI; the source checkout supplies `bootstrap.sh` and
the shared-runtime catalog. Choose the authorized control root once and reuse
it across projects; each project is registered separately below.

The installer entrypoint comes from the installed runtime source root; the
observed project/worktree is a separate read-only `--root <topic>` target. Use
the latest installed/bootstrap absolute entrypoint for that runtime; a topic
checkout's `./bootstrap.sh` is only for validating lifecycle-source changes and
may be stale.

Every command starts with the install root and explicit control root. The
persistent runtime defaults to the control root's ignored `.runtime/`:

```bash
INSTALL_ROOT=<absolute-installed-agent-canon-root>
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
ROOT=<authorized-parent-root>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$ROOT")
```

`--control-parent-root` is the authorized parent repository root and selects
the shared runtime authority. The effective runtime is always the
bootstrap-owned `<control-root>/.runtime/`; the private log checkout is the
sibling `<install-root-parent>/agent-canon-log`. Both are ignored or external
to the source checkout as appropriate. Eval, report, SQLite, log, and analysis output
remains under its declared external artifact root. There is no implicit
`$HOME`, `$HOME/.cache`, or `$HOME/.local` fallback.

When a resident is already active for the same control root, another source
checkout reuses that control-root runtime and the resident's named state volume.
This is a cross-checkout readback of one resident, not a source-checkout
runtime selection or a registry-bind fallback.

The command family is:

```bash
"$BOOTSTRAP" "${COMMON[@]}" install
"$BOOTSTRAP" "${COMMON[@]}" update
"$BOOTSTRAP" "${COMMON[@]}" sync --install-root "$HOME/agent-canon"
"$BOOTSTRAP" "${COMMON[@]}" scheduler enable
"$BOOTSTRAP" "${COMMON[@]}" scheduler status
"$BOOTSTRAP" "${COMMON[@]}" start
"$BOOTSTRAP" "${COMMON[@]}" status
"$BOOTSTRAP" "${COMMON[@]}" target add --root <project-root> --mode read-only
"$BOOTSTRAP" "${COMMON[@]}" codex prepare
"$BOOTSTRAP" "${COMMON[@]}" codex launch --project-root <project-root>
"$BOOTSTRAP" "${COMMON[@]}" tool run --root <project-root> <catalog-id> -- <args...>
"$BOOTSTRAP" "${COMMON[@]}" eval collect --root <project-root> --run-id <run-id>
"$BOOTSTRAP" "${COMMON[@]}" eval sync --run-id <run-id>
"$BOOTSTRAP" "${COMMON[@]}" stop
"$BOOTSTRAP" "${COMMON[@]}" rollback
"$BOOTSTRAP" "${COMMON[@]}" gc
"$BOOTSTRAP" "${COMMON[@]}" uninstall
```

The invocation cwd is informational only; it is not used to select runtime
state and no cwd warning is emitted. The flow is `cwd -> bootstrap.sh ->
install root -> control root -> <control-root>/.runtime/ -> resident
container`. `install` creates the verified image and resident, `update`
reconciles the current checkout in that resident, and `sync` pulls `origin
main`, then updates the image and resident. `status` reads back the active
image and resident health from `<control-root>/.runtime/`. `gc --dry-run` follows the
same identity and ownership reads without preparing or changing `.runtime/`;
`gc` performs the exact owned Docker cleanup under the replacement lock and
includes the resident controller's state/cache/lease GC receipt.

`target add` is explicit because the shared runtime never scans a workspace
or mounts a whole home directory. Shared tool targets are `read-only`; the
unsupported target-write mode and capability CLI have been retired rather than
silently downgraded. Authoring uses the tool's native diff/output and host Git
publication. Linked worktrees retain native Git access through a read-only bind
of their common Git directory at its original path. Outputs and
build directories remain checkout-local or use an explicitly named run-specific
external mount. Shared data/cache writes require parent-owned scope and
concurrency coordination; product resource limits are not inferred from this
toolresident contract. Container target selection is automatic and has no
separate checkout-mode flag. An existing project `--skip-build` request remains
an explicit build-reuse choice.

`install` is a clean reconstruction transition. After SourceSync has selected
the current source generation, it prepares the image, removes the owned
resident, and creates a new resident with an empty target projection. The
named volume retains receipts, pending spool, archive, and cache evidence.
A failed installation returns the original error and removes the failed
container. Run `install` again to recreate the resident. `update` and
`target add` may remove only syntactically valid, derived target registry entries whose host
source is missing, not a directory, or a symlink; all other live target
entries remain unchanged. `target add` applies the same stale entry cleanup
before adding the requested mapping and returns an unchanged receipt when
that mapping and the resident are already current. `start`, `exec`, and
`tool` never prune the registry: a missing registered target is a terminal
error in those execution paths.

The command emits a typed JSON receipt. Keep receipts under the selected
runtime root; they are operational evidence, not source files. A failed
operation returns a stable error code and preserves the previous state where
the operation has a generation or ownership boundary.

The host creates the canonical `.runtime/source-sync/source-sync.json` record
before any resident container is created and mounts the containing directory
read-only at `/var/lib/agent-canon/source-sync`. The host shell is the only
source-sync state writer. Resident status and dashboard readers consume the
nested mounted file; `container-state/source-sync.json` is not a state surface.

The source-sync record uses schema `agent-canon.source-sync.v1` and contains
`status`, `code`, `updated_at`, `source_root`, `remote`, `remote_url`, `branch`,
`source_head`, and `source_tree`. A `failed` record additionally contains
`failure`; a `success` record does not. Shell status and resident dashboard
readers accept only this complete shape. Legacy, incomplete, or wrongly typed
records are reported as unavailable and are replaced only by the next atomic
host sync transition.

### Install source transition

The public `install` and `sync` paths have one source transition after argument
parsing and under `replacement.lock`: `git -C <install-root> fetch origin main`
followed by `git -C <install-root> checkout --force -B main FETCH_HEAD`. Git
command or network failure is the only source transition failure; the final
HEAD and tree values in the source-sync receipt are telemetry.

Every sync also checks the latest stable native release when the explicit control
root is the user's home and `~/.local/bin/agent-canon` points into the managed
`~/.local/share/agent-canon/native/` layout. The updater inherits the installed
target, downloads with host `curl`, and uses the current CLI's existing
`template-bundle native-verify` to check source tag, provenance and archive contents.
It runs the candidate CLI before atomically switching the link and retains prior
versions. The existing 15-minute timer performs this check on every sync,
including runs whose source is already current. Native update and source/runtime
update results remain separate from archive delivery results.

After a successful source transition, sync selects the `:env-<key>` image and reuses the
resident when its environment and source/cache mounts are current. When a
candidate image pull fails, sync keeps the active resident, records
`source_image_deferred`, and continues archive delivery. The next sync retries
image preparation. A failure during resident replacement uses runtime rollback.
Foreign or unlabeled Docker resources remain outside this lifecycle.

## What is installed and where

`install` creates the runtime state directories and reuses an exact local image
or pulls the published GHCR image. If the image cannot be pulled, install and
update build it from `bootstrap/container/image/Dockerfile`. `install --local-build`
and `update --local-build` select that build directly when no exact local image
exists. Image preparation completes before install stops an existing resident;
a pull/build failure leaves that resident running. Live `sync` only pulls.
The image
is one OCI index for `linux/amd64` and `linux/arm64`; Docker selects the native
variant without a user platform selector. `start` creates or starts at most
one manifest-owned container. The image contains the Rust CLI, Python tools,
configured LSP servers, and the AgentCanon-owned eval definitions/configuration
needed to evaluate a source-free target. A matching pre-existing
image tag is adopted by exact ID without overwrite; an unowned pre-existing
image remains outside uninstall.

### Resident storage and identity

The resident runs with the caller UID:GID (`--user`). Volume initialization and
copy helpers use `0:0`. Docker mounts the named state volume at `/var/lib/agent-canon`
and binds the installed source and source-sync directory read-only. Under
`<control-parent-root>/.runtime/`, the host owns `host-state/` (image selection
and generation lock), `container-state/` (mount registry and global links),
and `source-sync/`. The install root supplies source independently of these paths.

After install, update, or rollback readback, `host-state/active-image.tsv`
atomically records the resident’s original `Config.Image` reference and its
immutable `Image` ID from the same Docker inspection. It does not resolve the
original tag again after the container has been created. Ordinary `start`, `status`, `target`, `tool`, and Codex routes consume
that record; they do not recompute an image tag. Candidate image
selection is limited to install/update/sync, and rollback may persist the
immutable ID used to recreate the resident.

`update` reads only the current AgentCanon checkout. It never fetches,
checks out, merges, rebases, resets, or pulls Git state. It selects the
environment key, reuses an exact local `:env-<key>` image when possible, and
otherwise pulls or builds that environment once. A handled pull/build or
activation failure restores the existing v2 generation, container, and image.
After a successful image change, `update` and `sync` keep only the active
image. Restore an older environment from its Git revision with `update`.
Under the replacement lock the host retires older local
tags only when the runtime label and the exact control-specific rollback tag
match the image ID. A unique matching GHCR environment tag is removed first,
then the rollback tag. Other tags or any container using the image (including
a stopped one) prevent removal. An inventory or removal failure warns and
leaves cleanup for a subsequent image change. Registry images are untouched.

`sync` is the one-shot source/update route. Under `replacement.lock`, it runs
`git -C <install-root> fetch origin main` followed by
`git -C <install-root> checkout --force -B main FETCH_HEAD`, leaving the
installed checkout on local `main` at the fetched remote revision. It publishes
the resulting source state, selects `:env-<key>`, and updates the resident only
when the environment or required mounts changed. Image or resident failure
never rolls back the source checkout; the previous resident is kept or restored
according to the existing runtime replacement route.
`main` and `latest` are discovery labels only and are never runtime identity.

For one-shot host operations on macOS use Bash 5 and a PATH with `flock`
(shared and exclusive descriptor locks). Control roots resolve through
`cd` and `pwd -P`. Bundle and export operations using GNU realpath options
require GNU coreutils on PATH. Run `bash bootstrap.sh --control-parent-root PATH gc --dry-run`
with the same shell and PATH used for lifecycle commands.

On Linux and WSL with a usable systemd user manager, the host `install` enables the
one-shot `agent-canon-sync.timer`; its service exits after one sync. The timer
is owned by `scheduler enable`, `disable`, `status`, and `uninstall`. Hosts
without systemd user support, macOS, and native Windows remain one-shot-only;
no daemon, webhook listener, cron route, or `loginctl enable-linger` is added.
`install` and `update` converge the explicit control-root Codex views. With
`$HOME` as control root, `~/.agents/skills` is one fixed directory link to the
Git-tracked `.codex/personal/skills` distribution, while `~/.codex/agents/<role>.toml`
to the tracked role file, and `~/.codex/config.toml` to the ignored personal
source under the AgentCanon checkout. An existing regular Codex config is moved
byte-for-byte (including mode) before linking; install/update apply the canonical
`model_context_window = 1050000` and
`model_auto_compact_token_limit = 900000` defaults while preserving other
personal TOML settings, and uninstall restores a regular file.
Foreign entries and foreign symlinks are preserved or
reported as warnings while the resident setup continues. The shared image
includes RTK. With the user's home as control root, installation also puts RTK
in `~/.local/bin` when that path is free. Linux uses the verified image binary;
macOS uses the official release installer. The host runs RTK's
`init -g --codex` command for the host Codex hook. For the default Codex home,
the installer trusts the standard RTK Bash declaration at its registered position
and adds `~/.local/share/rtk` to workspace-write roots for SQLite history.
Existing disabled hooks and conflicting trust decisions stay with the user.
Keep `~/.local/bin` on the Codex PATH. After restarting Codex, check `/hooks`
and compare an ordinary Git command with `rtk gain -H`. The executable,
hook and its settings remain available after AgentCanon uninstall.
Project hooks and user authentication, session,
history, cache, plugins, rules, MCP, and unrelated TUI/trust settings are outside this
projection. `codex prepare` remains the separate runtime-local isolated home
route: `CODEX_HOME/skills/agent-canon` links to the same distribution directory.
A correct link is retained during updates; foreign links or directories are
preserved with warnings. Git updates the distribution files without
a runtime generator, exchange copy, or directory replacement. Uninstall removes
the owned discovery link only.
The migration never scans or removes `~/.codex/skills/.system` or another user
entry.

For external Skills, use the
[target Codex installation route](../../agents/skills/README.md#external-skill-installation-and-updates).

The container is bounded by the manifest: two CPUs, 4 GiB memory, 512 PIDs,
network disabled, read-only root filesystem, all Linux capabilities dropped,
no-new-privileges, and a writable `/tmp` tmpfs. The default maximum is two
admitted tasks, one shared resident container, and a 30-minute task timeout
with a 10-second termination grace period. Runtime, task, cache, and archive
lease quotas are checked before garbage collection.

`codex prepare` creates a manifest-managed, isolated `codex-home/` beneath the
selected runtime root and `codex launch` sets `CODEX_HOME` only for the launched
process. Separately, with `$HOME` as explicit control root, install/update own
the complete global skills directory link, role links, and personal config link
described above. Uninstall removes only the skills directory link and restores
the regular personal config. Foreign Codex entries are not scanned or removed.
Start a new Codex session after an install or update.

When the resident is unavailable, a source-backed `UserPromptSubmit` hook
uses the installed native prompt checker on the host. It preserves secret
blocking without adding project mounts or writing telemetry. `PostToolUse`
records an availability warning and skips the resident projection.

## Targets, generations, and failure recovery

The target registry stores exact real paths and modes. A target update acquires
the lifecycle lock, closes task admission, waits for zero active tasks,
validates paths and collisions, starts a candidate generation, performs a
health observation and exact mount readback, then atomically switches
`current-generation`. The old generation becomes rollback state only after
the candidate is verified. Old and candidate containers are never intentionally
run at the same time.

If active tasks do not drain, the result is `mount_update_blocked` and the
current container is unchanged. If candidate activation or mount readback fails,
the candidate is quarantined and the old generation remains current. If the
old generation cannot be restored, the runtime reports `runtime_unavailable`
and preserves the pointer, quarantine receipt, and evidence for recovery.
`rollback` is allowed only with no active task and switches to the last
verified target registration on the same image. `status` is the first recovery command; inspect its
generation, container, target, limits, and receipt fields before retrying.

### Installation diagnostics

The container entrypoint's `verify-tools` command checks the installed image
against its dependency manifest and runs a small Markdown and KaTeX example
in the read-only runtime. CI runs the same activation as installation for each
architecture before publishing, with an empty writable cache and no network.
If activation fails during an update, the host restores the previous runtime.

The host reports pending or unavailable Docker health metadata and differences
from the default network, security, CPU, memory, and PID profile as warnings.
It proceeds directly to image verification and controller execution after Docker starts
the resident. Codex link collisions preserve the existing entry and defer that
optional setting. A failed optional Codex projection or post-install rollback
cleanup also produces a warning while the installed resident remains available.
Directory creation applies the required permissions through the existing
filesystem owner. The controller validates its task limits from the manifest;
the host owns Docker profile settings and observed ownership. Unused health
timings and duplicate host-profile checks are removed from the controller's
manifest requirements. Source/mount ownership and safe file operations retain their
existing boundaries, and Docker, image verification, and controller errors identify
the failed operation.

`stop` removes the owned container but retains runtime state and spool data.
`gc` removes only exact stale Docker container IDs and image tag references or
IDs carrying both the AgentCanon runtime label and the current control-root
label. It keeps the live resident, its original image reference and immutable ID,
active image state,
rollback identity, and images of kept containers. It never uses `docker system
prune`, prefix matching, or foreign/other-control resources. The resident
controller's existing GC continues to enforce completed, unpinned,
manifest-owned task/cache/archive semantics; an unpublished spool retains its
archive cache. `uninstall` removes only this installation's image,
container, and managed links after checking that no task is active. It retains
the external state, owner record, and receipts for absence readback; after that
readback the installation runtime directory may be removed as the final
task-owned cleanup. Foreign global Codex entries remain untouched; exact
AgentCanon-managed links are removed or restored as described above. Legacy
per-skill farms are not read. Uninstall removes only the AgentCanon-owned
`~/.agents/skills` directory link.

## Tool routes and compatibility

AgentCanon source maintenance, including topic checkouts, uses native formatter
and test commands through the shared resident. Source-root resolution identifies
that responsibility independently of the installation path. Product targets keep
their project-owned execution route; target admission and mount permissions apply
to both cases.

Rust first-class commands keep their existing public shape inside the shared
runtime, for example `agent-canon docs check`.
The [Markdown execution route](../design/formatting.md#markdown-execution)
starts the shared runtime and executes the document checker with its image
dependencies. Python tools do not
gain flat global executables. A catalog entry is runnable through `tool run`
using its typed descriptor and the normal registered-target/runtime checks. The
dispatcher rejects shell command strings and unknown catalog entries. Do not
infer that an internal Python file is a public catalog command.

## Evaluation and archive route

`eval collect` runs the selected producer in the tool plane and writes a
versioned collection plus receipt to the runtime-root spool. The collection
records run and task identity, target repository and HEAD, AgentCanon/tool
digest, family status, metrics, and a source-unchanged result. Eval output,
hook events, dashboards, summaries, and task reports never default to
AgentCanon `reports/`, `.agent-canon/`, `target/`, or another source path.
Producer code, role configuration, and eval manifests resolve from the
image-owned AgentCanon snapshot. `--root <project-root>` supplies only the
observed read-only target identity; the target is not required to copy
`agents/`, `.codex/`, or `eval/`. Producer failure is recorded
before export, and the Host adapter exports the pre-created output/log trees
without replacing that failure with a missing-path error.

`eval sync` hands the external spool to the existing archive owner,
`iwashita-nozomu/agent-canon-log`, through the typed host Git adapter. The
archive repository owns its branch, retention, and append-only policy.
Network or archive failure retains the spool and a failure receipt for retry;
it does not dirty AgentCanon source. Successful publication is complete only
after non-force push and remote ref/tree/blob readback. A local bare remote is
the focused end-to-end test fixture for this sequence.

The existing host scheduler's `sync` route also drains pending hook events,
eval runs with explicit sync requests, and private-feedback requests. These
deliveries are attempted after the source-refresh phase even when that phase
fails; failed publications retain their pending inputs for the next scheduled
retry. Eval continues to use the root `spool/<run-id>`, while private feedback
uses the separate resident `runtime/spool/private-feedback` path.

The archive checkout is a runtime lease under the selected runtime root. It is
not a submodule, vendor checkout, symlink, or required source-tree directory.
Secrets, authorization headers, SSH paths, and raw embedding payloads are not
written to receipts, evals, or logs.

## Cleanup and user movement

The normal movement is:

```text
install -> start -> target add -> status -> codex prepare -> codex launch
  -> tool run -> template export / eval collect -> eval sync -> stop -> gc -> uninstall
```

Use a distinct `<installation>` or task id when an independent lifecycle is
needed, but reuse the shared image and container for projects under the same
authorized control root. Never create a second container merely to isolate a
task; task cwd, locks, temporary files, reports, logs, and receipts are
isolated below the runtime root. Before deleting a runtime root, run `stop`,
`eval sync`, `gc`, and `uninstall`, then verify `status`/resource absence and
archive readback. Remove a runtime directory only after no pending spool,
rollback generation, or archive lease remains.

For Template or another parent repository, AgentCanon development uses a
parent-owned ignored clone workspace. The parent does not vendor AgentCanon,
mount its tests, or learn its internal eval names. Project tests run from the
project's own Docker/test runner; AgentCanon's tool container is not the
project execution environment.

## Related owners

- [Bootstrap design](../design/agent-canon-bootstrap-tool-runtime.md) owns the implementation contract.
- [Runtime log archive](runtime-log-archive.md) owns archive publication and readback.
- [Runtime profiles and checks](runtime-profiles-and-check-matrix.md) selects validation by changed surface.
- [AgentCanon update skill](../../agents/skills/agent-canon-update.md) owns source/update workflow.
- [Issue #841](https://github.com/iwashita-nozomu/agent-canon/issues/841) owns local bootstrap/runtime lifecycle.
- [Issue #821](https://github.com/iwashita-nozomu/agent-canon/issues/821) owns prebuilt artifact distribution; it is not the local lifecycle owner.
