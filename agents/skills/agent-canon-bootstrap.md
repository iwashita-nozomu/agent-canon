# AgentCanon Bootstrap
<!--
@dependency-start
contract skill
responsibility Owns the host-controlled lifecycle of the shared AgentCanon tool runtime.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime, target, and archive boundary
upstream implementation ../../bootstrap.sh sole host bootstrap entrypoint
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs typed control-plane implementation
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_dispatch.rs namespaced tool dispatch and parity boundary
downstream design ./agent-eval-accumulation.md eval evidence collection and archive handoff
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/bootstrap_runtime_native.rs lifecycle contract tests
downstream implementation ../../tests/tools/test_bootstrap_container_contract.py image and dispatch contract tests
@dependency-end
-->

## User Flow

Run AgentCanon tools in the shared runtime and project tests with the project runner.

## Command Shape

```bash
INSTALL_ROOT=<absolute-installed-agent-canon-root>
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
ROOT=<authorized-parent-workspace>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$ROOT")
"$BOOTSTRAP" "${COMMON[@]}" tool run --root <project-root> <catalog-id> -- <args...>
```

Use `exec --root <project-root> -- agent-canon <args>` for native AgentCanon commands.
Targets are read-only. Return tool output to the authorized writer on the
host. Keep runtime output in the control root's `.runtime`.

## Boundary

[Install and update](../../documents/runtime/bootstrap-runtime.md) prepare the tools.
For a failed operation, use its error to locate the cause and retry after repair.

The Codex hook can register a read-only target under existing user trust.
`codex launch` prepares the runtime and starts Codex on the host.
[Eval collection and publication](agent-eval-accumulation.md#required-flow)
use the image's producers and the host's authenticated archive adapter.
