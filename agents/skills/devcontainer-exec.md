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
downstream implementation ../../tests/agent_tools/test_execution_route_order.py command order regression
@dependency-end
-->

This is a compatibility skill for a caller that explicitly selected an
already-running project Dev Container. It does not own AgentCanon's Python,
Rust, or LSP tools and it does not create, build, or restart a container.

## Routing Boundary

- For AgentCanon tools, language servers, lifecycle, target registration,
  runtime state, or eval collection, use `$agent-canon-bootstrap`. The shared
  non-root tool container is controlled by `bootstrap.sh`; do not use a
  repository `.devcontainer` as its implementation or fallback.
- For project code, use the project's own `docker/` image and
  `test/testrunner.sh`/test list. Do not mount project tests into the AgentCanon
  tool container and do not make this skill discover project test names.
- Use this skill when the user or project contract selects a project Dev
  Container and its workspace/config selector. If the container is unavailable,
  use the project's existing container lifecycle owner to restore the selected
  execution route when the current request authorizes it. Keep any explicit
  environment requirement while completing independent work.
- Keep stdout, stderr, identity, container workspace, command, and exit/signal
  status intact. A non-zero result belongs to the selected project-container
  execution plane; it is not evidence about AgentCanon or project code outside
  that command.

## Compatibility Command

```bash
devcontainer exec --workspace-folder <project-root> [--config <selector>] \
  zsh -lc '<exact-project-command>'
```

Run this command first with the already selected workspace/config. Only after
failure, inspect the relevant route; use `id` or `pwd` with that same selector
only when identity or workspace is unresolved by the failure output. A successful
command needs no such probes. Use `zsh -lic` only when interactive startup is part
of the request. Do not add temporary probes outside an authorized target; if one
is required, preserve unknown state and prove cleanup.

## Closeout

Report any associated repository-qualified Issue/PR, selector, workspace,
identity when available from execution or failure diagnosis, execution plane,
exact command, output, exit/signal, and any container lifecycle or cleanup
evidence. This skill's success proves only
the requested command inside an existing project container; it does not prove
AgentCanon bootstrap health, tool parity, project image build, or project test
suite success.
