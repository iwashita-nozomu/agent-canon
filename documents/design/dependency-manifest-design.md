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

This design defines the optional manifest used by an explicitly selected
dependency analysis. Ordinary edits and PRs do not require a manifest or a
repository-wide header check. Existing annotated files declare the context
readers may need before and after a change.

## Reader Map

Read the syntax and relation semantics before editing an annotation. The native
source parser and graph tools own parsing and diagnostics.

## Goals

- Locate prerequisite design, implementation, environment, and evidence files.
- Derive dependency facts from tracked source without persisted graph authority.
- Support bounded source review and deterministic graph projections.

## Non-Goals

The manifest is not a package installation plan, a complete code-call graph,
or a prerequisite for ordinary changes. It does not replace language tooling or
SCIP symbol evidence.

## Environment Dependencies

Project dependencies and versions belong in the project's package and build
configuration. AgentCanon's Rust CLI uses rustup and `Cargo.lock`.

## Explicit Dependency Analysis Route

When selected, repository review scans source manifests, validates syntax and
relations, and may emit TSV/DOT or edit-scope projections. Missing annotations
are report-only unless a caller explicitly selects strict coverage. This route
does not require a persisted graph runtime.

## Manifest Block

The file-type comment syntax wraps a common line-oriented block.

```text
@dependency-start
contract design
responsibility Describes the module boundary and its consumers.
upstream design ../../agents/canonical/CODEX_WORKFLOW.md workflow contract
downstream implementation ../tests/test_example.py verifies behavior
@dependency-end
```

Each block has one `contract <registered-kind>` line and one
`responsibility <short description>` line. A dependency uses
`<direction> <kind> <relative-path> <reason...>`, with direction `upstream` or
`downstream`. Relation kinds are `design`, `implementation`, `environment`,
and `reference`. Each dependency occupies one line. Omit empty directions.

Paths resolve from the declaring file's repository-relative parent and are
normalized before graph queries. Absolute paths and paths escaping the root are
rejected with typed diagnostics. Targets must resolve within the selected
repository.

For non-reference relations, `upstream` records an actual prerequisite and
`downstream` records a consumer of that prerequisite. A `reference` records
non-authoritative evidence. References are excluded from prerequisite ordering
and cycle detection. Do not add an invented edge to silence an isolation
finding.

## Dependency Kinds

- `design` identifies specifications, design decisions, workflows, and schemas.
- `implementation` identifies source, tests, runtime consumers, and generated inputs or outputs.
- `environment` identifies a real build, CI, lock, tool, or runtime assumption.
- `reference` identifies non-authoritative notes or evidence.

`test` is a file-level contract classification, not a dependency relation.
Declare a dependency on test code as `implementation`.

## Contract Kinds

Contract kinds classify a whole file. Their registered names are owned by
[`dependency-contract-kinds.toml`](dependency-contract-kinds.toml). The kind
does not determine the meanings of its dependency edges.

## Comment Wrapping

Keep the markers and DSL identical across file types. Use that type's comment
syntax. The scanner reads blocks in the first 80 lines after allowed
frontmatter, titles, shebangs, or encoding comments.

```markdown
<!--
@dependency-start
contract design
responsibility Defines the contract for a source surface.
@dependency-end
-->
```

```python
# @dependency-start
# contract tool
# responsibility Implements a repository tool.
# @dependency-end
```

## Upstream And Downstream Graphs

The views identify prerequisites and their consumers. For cycle checks, both
spellings normalize to one prerequisite edge. A matching reverse declaration
does not create a cycle. `reference` relations remain visible in projections
but do not establish prerequisite ordering.

## Source-Derived Analysis

The native source graph and `GraphClient` derive dependency facts from tracked
source. The public native query routes are `agent-canon graph-client query`
and `agent-canon graph-client context`. The TSV review projection contains normalized, sorted declarations.
SCIP symbol definitions and references are separate evidence and are not
mirrored by this dependency projection. A supplied graph view is rendering
input, not evidence that source manifests pass validation.

Issue records are external authority rather than traversed source documents.
Active canon may cite repository-qualified Issue URLs or numbers.

## Responsibility-First Search-To-Edit-Scope Expansion

When a selected repository review uses text-search hits, pass those paths to
the existing dependency review tool. Its edit-scope output distinguishes the
search hit from declared and incoming dependency candidates. The Issue or PR
records which candidates are in scope when that distinction affects the edit.

## Bidirectional Consistency

Reverse declarations are checked only when the caller selects bidirectional
review. A matching reverse edge uses the same relation kind and opposite
direction. The checker reports missing reverse edges and kind mismatches.

## Isolated Manifests

A manifest is isolated only when it is neither an edge source nor a target in
the full source topology. Review selection does not discard incoming edges
from unselected files. Repair a missing relationship only when source evidence
supports it.

## Self Reference And Cycles

Self references are errors. Cycle checks compute strongly connected components
from the full normalized topology, then apply any selected-path scope to the
reported components. Cycles fail by default. `--cycle-report-only` reports
cycle debt while retaining failures for parsing, projection, isolation, and
self reference. Missing annotations remain report-only unless strict coverage
was selected.

## Tool Split

The native parser owns complete-file parsing and source snapshots. The source
graph derives dependency facts. Shell review tools select scope and format
projections. Indexers own symbol evidence, and project language tools own point
diagnostics. The shell tools are `scan_dependency_headers.sh`,
`check_dependency_header_format.sh`, `check_dependency_graph.sh`, and
`run_repo_dependency_review.sh`. Tool options are documented with their commands.

## Usage Boundary

This is an opt-in source-analysis contract. Its annotations and graph checks
do not add ordinary editing, PR, or CI gates.
