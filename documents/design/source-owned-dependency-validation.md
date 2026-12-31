# Source-Owned Dependency Validation

<!--
@dependency-start
contract design
responsibility Defines source authority and runtime ownership for dependency validation.
upstream design dependency-manifest-design.md dependency DSL and graph semantics
downstream design ../../agents/canonical/CLI_ENTRYPOINTS.md public source command routes
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs derives source facts
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs parses selected manifests
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates headers
downstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh runs selected review
@dependency-end
-->

The tracked dependency annotations are authoritative for dependency facts.
Native source queries derive them directly. Persisted graph data may support
other operations, but its absence or staleness cannot change source validation.
The manifest syntax and relation meanings are defined by
[Dependency Manifest Design](dependency-manifest-design.md).

## Authority Invariants

- Resolve each dependency from its declaring file and keep it inside the selected repository root.
- Validate declared source and generated-view bindings before deriving facts.
- Normalize paths and derive stable fact identities from canonical source data.
- Do not use a persisted graph as fallback or tie-break for source validation.

## Consumer Routing

Header checks, source graph queries, context queries, and the explicitly
selected repository review use the same source authority. The native
`GraphClient` exposes typed source-derived queries. SCIP and other project
indexes remain the owners of other relation evidence.

## Explicit Dependency Analysis

Dependency completeness and graph review are opt-in. Ordinary edits, PRs, and
CI do not require a complete header inventory or a graph receipt.

## Repository Review Contract

The selected [source review](../../tools/analysis/dependencies/run_repo_dependency_review.sh)
validates syntax and relations directly from tracked source. Optional cycle,
reverse-edge, and strict-coverage checks remain caller-selected.

## Compatibility Boundary

Existing typed responses may preserve API shape, but persisted graph state does
not become source authority. Removed graph routes are not aliases for selected
source analysis.
