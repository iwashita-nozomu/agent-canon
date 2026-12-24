<!--
@dependency-start
contract reference
responsibility Explains the standalone AgentCanon runtime-surface inventory and archive boundary.
upstream design ./bootstrap-runtime.md bootstrap lifecycle and resource policy
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/skill_projection_registry.rs resolves native generated skill owners
@dependency-end
-->

# AgentCanon Runtime Surfaces

This inventory grants no parent synchronization or mutation authority. Projects keep their own source and use [host bootstrap](bootstrap-runtime.md#one-command-family).

## Owned surfaces

[The manifest](shared-runtime-surfaces.toml) records the standalone source classifications. Read the manifest and tracked paths directly with Git; generated skill ownership is resolved by the source dependency graph.

## Boundary

AgentCanon has no managed runtime service. Use [the runtime contract](bootstrap-runtime.md#hostcontainer-activation-boundary) and [archive boundary](runtime-log-archive.md) for read-only source, external evidence, outputs and credentials.

## Validation

Use [selected runtime checks](runtime-profiles-and-check-matrix.md#check-matrix) only for the changed responsibility.
