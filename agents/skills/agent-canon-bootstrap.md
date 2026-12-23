# AgentCanon Bootstrap
<!--
@dependency-start
contract skill
responsibility Owns the host-controlled lifecycle of the shared AgentCanon tool runtime.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime, target, and archive boundary
upstream implementation ../../bootstrap.sh sole host bootstrap entrypoint
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs typed control-plane implementation
downstream design ./agent-eval-accumulation.md eval evidence collection and archive handoff
downstream implementation ../../tests/tools/test_bootstrap_container_contract.py image and dispatch contract tests
@dependency-end
-->

## User Flow

Use the project runner, native Codex and external tools directly.

## Command Shape

```bash
agent-canon <command> <args...>
```

AgentCanon bootstrap only maintains installation and its own evidence archive. It is not an execution entrypoint.

## Boundary

[Install and update](../../documents/runtime/bootstrap-runtime.md) prepare the tools.
For a failed operation, use its error to locate the cause and retry after repair.

Native Codex invokes the prompt checker and passive observation directly.
[Eval collection and publication](agent-eval-accumulation.md#required-flow)
use the image's producers and the host's authenticated archive adapter.
