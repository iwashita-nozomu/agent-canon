# devcontainer-exec
<!--
@dependency-start
contract skill
responsibility Preserves a narrow compatibility route for an explicitly selected project Dev Container.
upstream design ../canonical/skills.md public skill registry
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md AgentCanon tool-container boundary
upstream design ./agent-canon-bootstrap.md shared AgentCanon tool-runtime owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs runtime discovery shim
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs prompt route
@dependency-end
-->

## Routing Boundary

Use this command for an explicitly selected project Dev Container. Use the
[shared runtime](agent-canon-bootstrap.md#command-shape) for AgentCanon tools
and the project runner for its tests.

```bash
devcontainer exec --workspace-folder <project-root> [--config <selector>] \
  zsh -lc '<exact-project-command>'
```

Use the project's configured workspace, user and shell. Check identity or
working directory with the same selector when a failure points to them.
Report the command, environment and outcome.
