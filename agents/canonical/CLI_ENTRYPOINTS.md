# AgentCanon CLI Entrypoints

<!--
@dependency-start
contract reference
responsibility Defines the sole Host entrypoint and typed command routes for the standalone AgentCanon runtime.
upstream implementation ../../bootstrap.sh owns Host lifecycle admission
upstream design ../../documents/runtime/bootstrap-runtime.md owns runtime, target, eval, and cleanup semantics
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs implements the command family
downstream design ./CODEX_WORKFLOW.md consumes task and closeout routes
@dependency-end
-->

## Host entrypoint

Standalone native commands use the release-installed `agent-canon` on PATH.
Shared-runtime catalog tools use the installed `bootstrap.sh` with explicit
install, control and target roots. AgentCanon source commands, builds and tests
use that runtime's current-source binary. Host release archives are updated
separately from the source and Skill sync.

```bash
INSTALL_ROOT=/absolute/path/to/agent-canon
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
CONTROL=<authorized-control-root>
TARGET=<selected-source-or-project-root>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$CONTROL")

"$BOOTSTRAP" "${COMMON[@]}" install
"$BOOTSTRAP" "${COMMON[@]}" start
"$BOOTSTRAP" "${COMMON[@]}" target add --root "$TARGET" --mode read-only
```

The control root is explicit on every call. Bootstrap stores reconstructible
state in the control root's ignored `.runtime/`; the host lifecycle command has
no separate runtime-root override. A target is not discovered by scanning the
parent workspace.

## Tool commands

Use a catalog ID for a typed public tool command:

```bash
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$TARGET" route -- --list
```

Use the explicit argv-only route for a caller-selected command. The command
runs inside the resident tool container with the target as its working
directory:

```bash
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph build --root . --profile default --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph status --root . --profile default --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph query --root . --profile default --all --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph context --root . --profile default --path README.md --format json
```

No route accepts a shell command string. Python tools use their image path or
a catalog ID; they do not gain flat global executable names.

## Task and Codex routes

Task admission and release are explicit:

```bash
"$BOOTSTRAP" "${COMMON[@]}" task admit --task-id <task-id> --root "$TARGET"
"$BOOTSTRAP" "${COMMON[@]}" task release --task-id <task-id> --outcome completed
```

`install` and `update` create one explicit control-root directory link for
skills, per-file role links, and the personal `~/.codex/config.toml` source.
They preserve foreign entries and do not link project hooks or
authentication/session/cache state. `codex launch` prepares and exports the
isolated Codex home, then sets `CODEX_HOME` only for the launched child.

```bash
"$BOOTSTRAP" "${COMMON[@]}" codex launch --project-root "$TARGET"
```

Use `codex prepare` separately only when preparing the isolated home without
starting Codex.

## Evaluation and archive

```bash
"$BOOTSTRAP" "${COMMON[@]}" eval collect --root "$TARGET" --run-id <run-id>
"$BOOTSTRAP" "${COMMON[@]}" eval sync --run-id <run-id>
```

Collection runs the registered producers inside the tool image. Sync is the
Host Git publication adapter and completes only after remote ref/tree/blob
readback from `agent-canon-log`.

## Closeout

Read `status` when needed. Choose stop, garbage collection, or uninstall only for
its purpose and with the applicable authority; ordinary task completion does not
stop or remove the shared installation. See [cleanup and recovery](../../CONTAINER_OPERATIONS.md#cleanup-and-recovery)
for ownership, preservation, and readback. Never use `docker system prune`.

Project builds, tests, GPU selection, and application dependencies remain
project-owned and do not run through this tool container.
