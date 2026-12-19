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
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_drift.rs consumes source-derived dependency facts
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_search.rs routes selected dependency requests through the source graph owner
downstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh owns source review and opt-in graph preparation
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/graph_client_source_projection_native.rs verifies source projection invariants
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

The same tracked files were used twice:

1. a graph producer parsed them into persisted graph state;
2. validators and search consumers required that persisted state to be fresh
   before accepting facts that could be derived from the tracked files directly.

This coupled source correctness to Cargo or binary availability, database state,
producer identity, profile identity, runtime evidence, and snapshot freshness.
A document-only or small source change could therefore fail because an optional
projection was unavailable even when the source contract was locally decidable.

## Mathematical Model

Let:

- $S$ be the finite set of tracked source bytes and canonical projection
  bindings selected for one repository state;
- $P(S)$ be the deterministic dependency projection obtained by parsing the
  manifest block of each selected text file;
- $R$ be persisted graph runtime state, including database bytes, producer
  identity, profile identity, and runtime-evidence identity;
- $C(S,R)$ be an optional cached or enriched graph representation;
- $V(S)$ be a source validation predicate.

For every property owned by dependency headers, source paths, contract kinds,
relation closure, or source-backed design evidence, correctness is defined as

```text
V(S)
```

and not as

```text
V(C(S, R), R).
```

The optional graph may satisfy $C(S,R)=P(S)+E(S,R)$ for additional relations or
runtime evidence $E$, but it is not an authority for facts already determined by
$S$. Deleting, staling, or never creating $R$ therefore cannot change the result
of $V(S)$.

## Authority Invariants

### Source is the sole correctness authority

Tracked source plus canonical parent-view bindings owns dependency facts through `tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs`. Dependency query/context
consumers used by validation, drift checks, bounded search, and prose ingestion read those bytes directly through `tools/runtime/dispatch/agent-canon/src/graph_client.rs`. A persisted snapshot is never consulted as a
fallback or tie-breaker.

### Parsing fails closed

The source projection rejects malformed dependency lines, unsupported direction
or kind values, incomplete markers, repository-root escape, unreadable canonical
source, and inconsistent projection bindings. Runtime unavailability cannot turn
one of these findings into success.

### Projection is deterministic

For a fixed $S$, normalized paths, edge order, node IDs, fact IDs, context
closure, source hashes, and projection fingerprints are deterministic. Ordering
is lexical after path normalization. Stable IDs are SHA-256 hashes of canonical
record tuples, not process-local counters or database row IDs.

### Canonical path containment

Every relative target is resolved from the canonical source file in
`tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs`. The resolved path must remain
below the selected repository root. Parent views are mapped by

### Cache and runtime state are non-authoritative

Persisted graph state may accelerate explicit analysis or carry relations that
cannot be obtained from dependency headers alone. It may be stale, incomplete,
or unavailable without changing source validation. No source consumer silently
falls back from a parse error to cached facts.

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

Dependency headers and source-derived graph projections remain available through
the selected dependency-analysis route. The normal PR and CI routes do not run
header-completeness checks or consume dependency-specific receipts.

Persisted graph commands remain explicit analysis capabilities. They are not
used as an implicit substitute for the tracked source or as a prerequisite for
ordinary file edits and PRs.

## Repository Review Contract

`tools/analysis/dependencies/run_repo_dependency_review.sh` is source-owned by default. Its normal route
uses source scan, format, relation/cycle, TSV/DOT, and edit-scope projections in `tools/analysis/dependencies/run_repo_dependency_review.sh`;
it does not require a graph executable, persisted database, or graph status in `tools/analysis/dependencies/run_repo_dependency_review.sh`. `--ensure-graph` is a separate opt-in operation that performs
persisted graph status/build preparation and exits before source review.

### Normalized cycle review and snapshot reuse (Issue #1306)

The existing source parser, review TSV exporter, and shell checker already own
this work. Reuse them rather than adding a parser, database, registry, wrapper,
or mandatory gate. Direction spelling is normalized only for cycle ordering:
prerequisite to consumer, with reciprocal declarations coalesced. SCCs must be
computed before selected/changed filtering because an unchanged node can close
a cycle. Scope filters complete components by node intersection; an empty scope
is not a full review. Incoming-only isolation and reverse lookup likewise use
the complete topology.

Compute SCCs over the complete normalized topology before applying selected or
changed reporting scope. Preserve O(V + E) graph traversal work apart from
deterministic ordering costs, and avoid recursion-depth-dependent failure.
The graph owner selects an algorithm that meets these guarantees. Emit
deterministic components, not traversal paths.

A single inventory uses one consistent generated-view projection throughout
path resolution and manifest parsing. A supplied valid projection, including
an empty projection, is authoritative; do not rediscover the catalog or reread it
per path. Ordinary source paths and non-generated, non-glob targets resolve
without catalog reads. Full inventory discovery obtains and validates the
catalog once; generated views require a valid binding and available canonical
source. Keep reuse local to that inventory so later catalog changes remain
visible. Preserve the path owner's root-containment, missing-source, and symlink
behavior.

## Compatibility Boundary

Existing output schemas and typed fact objects are retained where practical so
source consumers do not need a simultaneous rewrite. Compatibility applies only
to response shape. It does not preserve the previous authority of persisted
snapshots.

The native `GraphClient` API is the source-owned adapter for explicit dependency analysis
and persisted graph operations. PR graph selection was removed with the
dependency-specific PR gate; it is not an alias for the selected analysis route.

## Non-Goals

- removing the Rust graph CLI, SQLite schema, or graph visualization;
- replacing dependency headers with another manifest or mirror database;
- making malformed source warnings non-blocking;
- changing the declaration DSL, registered kinds, or bidirectional policy;
- changing runtime-event archive semantics;
- adding an alternate fallback parser for persisted graph consumers;
- renaming every graph-related symbol in the same change.

## Evidence And Assumption Ledger

- `DSL` assumption: relation syntax and registered kinds are owned by
  [documents/design/dependency-manifest-design.md](dependency-manifest-design.md) and parsed by
  `tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs`.
- `normalization` assumption: canonical path and surface binding normalization
  is owned by `tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs`.
- Evidence sources: source projection and regression tests are
  `tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs` and the focused
  dependency-analysis tests.
- Parent-doc alignment: relation and runtime authority remain governed by
  [documents/design/dependency-manifest-design.md](dependency-manifest-design.md).

## Validation

The focused validation set for dependency analysis should cover the selected
source parser/review route and its explicit graph-runtime boundary. The normal
PR shell has no dependency-header gate or receipt handoff; broader repository
checks remain owned by their selected routes.

## Migration Result

After this change, graph runtime is an explicit analysis capability rather than
a prerequisite for dependency correctness. The architecture preserves the graph
feature while restoring the dependency direction:

```text
tracked source -> optional graph projection
```

and forbids the inverse authority relation:

```text
persisted graph runtime -/-> tracked-source correctness
```
