# Dependency Manifest Design

<!--
@dependency-start
contract design
responsibility Defines the optional dependency manifest DSL and source-analysis semantics.
downstream design source-owned-dependency-validation.md assigns source authority
downstream design dependency-contract-kinds.toml registers file-level contract kinds
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs parses manifests
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs derives dependency facts
downstream implementation ../../tools/analysis/dependencies/check_dependency_graph.sh validates graph relations
downstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh runs selected repository review
downstream implementation ../../tools/bin/agent-canon exposes the stable graph command
downstream design ../structured-analysis/graph-dsl.md projects dependency evidence into Graph DSL Core
@dependency-end
-->

The dependency graph is an optional view of tracked source. It helps locate
prerequisites and consumers when a change crosses a file boundary.

## Manifest Block

Use the file's comment syntax in the first 80 lines. A block declares a
[registered file kind](dependency-contract-kinds.toml), a responsibility
and the relations supported by the source.

```text
@dependency-start
contract design
responsibility Describes the module boundary and its consumers.
upstream design ../../agents/canonical/CODEX_WORKFLOW.md workflow contract
downstream implementation ../tests/test_example.py verifies behavior
@dependency-end
```

Each relation has a direction, a kind, a target and a reason. Resolve the
target relative to the declaring file and keep it inside the repository.

## Dependency Kinds

- `design` connects specifications, schemas and workflows.
- `implementation` connects code, tests and generated inputs or outputs.
- `environment` identifies build or runtime requirements.
- `reference` links supporting material outside the prerequisite order.

## Source-Derived Analysis

`agent-canon graph-client query` and `agent-canon graph-client context`
read the graph derived from tracked source. Search hits locate possible
changes. Incoming and outgoing declarations show their context.

`upstream` points to a prerequisite, `downstream` to a consumer.
The two directions describe the same edge from opposite ends.
Bidirectional review checks for a matching reverse declaration when selected.

Cycle analysis finds strongly connected components in the full graph before
selecting affected components. Isolated files have no incoming or outgoing
edges. `--cycle-report-only` reports cycles while preserving errors for
malformed declarations, missing projections, isolation and self-reference.

The [review tools](../tools/README.md) expose scanning, format checks and
graph analysis. Language tools provide symbol-level references.
