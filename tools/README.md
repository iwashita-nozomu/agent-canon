# AgentCanon tools

<!--
@dependency-start
contract tool
responsibility Documents the standalone AgentCanon tool surface and execution-plane boundary.
upstream design ../documents/runtime/bootstrap-runtime.md shared bootstrap user contract
upstream design ../documents/runtime/runtime-log-archive.md external archive publication contract
upstream implementation ../bootstrap/host/lifecycle/entrypoint.sh host distribution
upstream implementation runtime/dispatch/agent-canon/src/runtime_boundary.rs external artifact boundary
upstream design catalog.yaml public tool registry
downstream implementation runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates catalog documentation
@dependency-end
-->

AgentCanon owns the Rust CLI, shell entry points and [tool catalog](catalog.yaml).
Projects own their automation, tests and execution environments.

Use `agent-canon tool-catalog` to list public commands from `tools/catalog.yaml`.
[Command guides](../documents/tools/README.md) describe their inputs and outputs.
See [installation](../README.md#quick-install) for the host setup and
[release distribution](../README.md#native-cli-distribution) for executable selection.

## Native CLI release workflow

The CLI, Python provider and skill MCP share the [Cargo workspace](Cargo.toml) and lockfile.

The workflow invokes the release owner from the checked-out source:

```sh
cargo run --locked \
  --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml \
  -- native-release <operation>
```

`native-release prepare` assigns the version and validates the mainline source,
`select-artifacts` selects retained CI attempts, and `publish` verifies, resumes,
and reads back a GitHub draft release. Build jobs invoke package creation and
verification from the same checkout's native executable. Windows rebuild
compares the verified packages and executable with standard `cmp` and `diff`.

## Maintenance

- [Automation and templates](agent/README.md)
- [Static analysis](validation/code/static/README.md)
- [Validation](../documents/runtime/runtime-profiles-and-check-matrix.md)
- [Source changes and delivery](../agents/skills/agent-canon-update.md)

Use the [external runtime](../documents/runtime/bootstrap-runtime.md) for generated files.
The [archive](../documents/runtime/runtime-log-archive.md) handles publication and readback.
