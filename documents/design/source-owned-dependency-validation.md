# Source-Owned Dependency Validation

<!--
@dependency-start
contract design
responsibility Defines the authority boundary between tracked dependency source and optional persisted graph analysis.
upstream design dependency-manifest-design.md dependency manifest DSL, relation, and review semantics
downstream design ../../agents/canonical/CLI_ENTRYPOINTS.md public source and persisted graph command routes
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs derives source dependency facts
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph_client.rs exposes typed source dependency queries and explicit graph runtime commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs owns the explicit graph-analysis source snapshot parser
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates selected canonical source manifests
downstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh owns source review and opt-in graph preparation
downstream implementation ../../tests/agent_tools/test_check_dependency_headers.py verifies source header regression coverage
@dependency-end
-->

This design specializes the dependency-manifest design for authority and runtime
ownership in `tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs`. It replaces the
former assumption that dependency correctness must be read from persisted graph state. The native
`GraphClient` API retains persisted operations for explicit graph analysis. The manifest DSL, relation meanings,
bidirectional review, cycle review, and changed-path selection remain owned by
[dependency-manifest-design.md](dependency-manifest-design.md).

## Problem

Persisted graph availability, build tooling and freshness do not determine facts already decidable from tracked source.

## Mathematical Model

Let $S$ be the selected tracked bytes and canonical bindings, $P(S)$ their deterministic dependency projection, and $R$ persisted graph state. Validate source properties as $V(S)$, independent of $R$. An optional $C(S,R)=P(S)+E(S,R)$ can add relations/evidence but never decides facts owned by $S$.

## Authority Invariants

- Tracked source and canonical parent-view bindings own dependency facts. No runtime fallback or tie-break.
- Reject malformed or incomplete headers, unsupported direction/kind, root escape, unreadable source and inconsistent bindings. Graph availability cannot turn any rejection into success.
- Normalize paths before lexical ordering. Node/fact IDs use SHA-256 of canonical tuples, not counters or row IDs; closure, hashes and fingerprints are deterministic.
- Resolve relative targets from the canonical declaring file and keep them inside the selected repository root. Persisted graphs may be stale, incomplete or absent without changing source validation.

## Consumer Routing

| Consumer | Authority | Persisted graph required |
| --- | --- | --- |
| changed-file dependency header check | canonical tracked source | no |
| tool/convention drift links | canonical tracked source | no |
| vector-search dependency context | canonical tracked source | no |
| repository dependency review and TSV/DOT rendering | canonical tracked source | no |
| explicit `graph build` / `graph status` | persisted graph runtime | yes |
| non-dependency graph relations and token graph context | persisted graph runtime | yes |

The native `GraphClient` API retains the typed response boundary. Its
full-repository dependency query and tokenless path context are source-derived.
`build`, `status`, non-dependency relation queries, and token context remain
explicit persisted-graph operations. This split prevents broad caller churn
without making graph runtime state implicit.

## Explicit Dependency Analysis

Only selected dependency analysis uses these checks. Ordinary edits, PRs and CI require neither dependency completeness nor a receipt from graph runtime.

## Repository Review Contract

The [source review](../../tools/analysis/dependencies/run_repo_dependency_review.sh) defaults to scan, format, relation/cycle, TSV/DOT and edit scope directly from source. Explicit `--ensure-graph` prepares persisted graph state and exits before source review.

### Normalized cycle review and snapshot reuse (Issue #1306)

Use the existing parser, review TSV exporter and checker. For SCC reporting, normalize to prerequisite→consumer and coalesce reciprocal declarations. Compute full-topology SCCs before selection, with $O(V+E)$ traversal apart from deterministic ordering and no recursion-depth failure. Scope intersects complete components; empty scope yields no components. Isolation/reverse lookup also use full topology.

Within one inventory reuse one validated generated-view projection, including an explicit empty one. Ordinary source and non-generated non-glob targets do not read the catalog; full discovery validates it once. Generated views require valid binding and readable canonical source. Preserve containment and symlink handling; reuse does not outlive the inventory.

## Compatibility Boundary

Existing typed responses may retain their shape, never persisted authority. The removed PR graph route is not an alias for selected analysis.

## Non-Goals

This boundary changes neither the manifest DSL nor graph, archive and review features owned elsewhere.

## Validation

Check the selected source parser/review and graph-runtime paths separately with focused tests. This path does not expand normal PR validation.
