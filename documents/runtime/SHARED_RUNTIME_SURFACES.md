<!--
@dependency-start
contract reference
responsibility Explains the standalone AgentCanon runtime-surface inventory and archive boundary.
upstream design ./bootstrap-runtime.md bootstrap lifecycle and resource policy
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/surface_manifest.rs validates native source classifications
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/skill_projection_registry.rs resolves native generated skill owners
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs consumes normalized classifications
@dependency-end
-->

# AgentCanon Runtime Surfaces

This inventory grants no parent synchronization or mutation authority. Projects keep their own source and use [host bootstrap](bootstrap-runtime.md#one-command-family).

## Owned surfaces

[The manifest](shared-runtime-surfaces.toml) classifies `bootstrap/` lifecycle/image, `tools/` adapters/orchestration, `eval/` definitions/checkers, and the standalone Rust CLI in `tools/runtime/dispatch/agent-canon/`. `normalized-snapshot` emits `agent-canon.surface-manifest.v2` including `generated_projections`; its canonical mapping resolves skill shims to owners without creating them.

Native producer v3 (`agent-canon.surface-manifest-producer.v3`) binds the current executable path/SHA-256, source root and canonical in-root regular manifest. Only the current native executable may be outside root. It needs no Python and does not fall back. Explicit Python producers use v2 with matched canonical in-root producer/manifest hashes and both supplied path and identity. The former owned Python entrypoint is retired; the skill-projection library still supports the source-only Python graph and independent migration oracle.

Graph build/status bind explicit producer replay and reject content change. Query/context use the current root's native identity; do not relabel an external v2 graph as v3. Default status requires rebuild if identities differ; missing/invalid persisted evidence is stale or rejected.

## Boundary

The resident is a tool environment, not the project runner. Use [the runtime contract](bootstrap-runtime.md#hostcontainer-activation-boundary) and [archive boundary](runtime-log-archive.md) for read-only source, external evidence, outputs and credentials.

## Validation

Use the native surface-manifest producer and [selected runtime checks](runtime-profiles-and-check-matrix.md#check-matrix), not a second registry.
