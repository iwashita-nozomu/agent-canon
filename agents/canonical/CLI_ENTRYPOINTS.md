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

## Direct execution

Use the project's Make/Compose, the selected scheduler, or native CLI directly from the project. Use `agent-canon <command>` only for AgentCanon's own tools; `agent-canon tool-catalog` is a discovery index, not a dispatcher.

Use the standard `codex` command or application to start a session. Installation and update distribute skills, role definitions and configuration; they do not launch Codex or register project execution.

The archive and install commands below use an explicit control root.

```bash
INSTALL_ROOT=/absolute/path/to/agent-canon
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
CONTROL=<authorized-control-root>
TARGET=<selected-source-or-project-root>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$CONTROL")
```

## Evaluation and archive

Run the selected native evaluator with an external runtime root. Main CI
collects artifacts without a shared runtime. Use the existing [archive
owner](../../documents/runtime/runtime-log-archive.md) to publish evidence.

## Closeout

Use [cleanup and recovery](../../CONTAINER_OPERATIONS.md#cleanup-and-recovery)
for authorized maintenance. Normal tasks share the running installation.

Project builds, tests, GPU selection, and application dependencies remain
project-owned and do not run through this tool container.
