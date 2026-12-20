# Dependency Manifest Design

<!--
@dependency-start
contract design
responsibility Defines the optional dependency manifest DSL and validation model for explicitly selected analysis.
downstream design source-owned-dependency-validation.md applies the DSL to source-owned validation
downstream design dependency-contract-kinds.toml registered dependency header contract kinds
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates selected-file manifests
downstream implementation ../../tools/analysis/dependencies/scan_dependency_headers.sh scans manifest marker coverage
downstream implementation ../../tools/validation/semantic/dependencies/check_dependency_header_format.sh validates manifest syntax and contract kinds
downstream implementation ../../tools/analysis/dependencies/check_dependency_graph.sh validates manifest graph semantics
downstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh wraps repo-wide dependency review
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest_graph.rs renders dependency graph review artifacts
downstream implementation ../../tests/agent_tools/test_check_dependency_headers.py verifies the native manifest checker CLI
downstream implementation ../../tests/agent_tools/test_dependency_manifest_tools.py verifies manifest shell tools
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs owns the sole complete-file manifest parser and source snapshot
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph.rs owns canonical graph materialization and queries
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/structured_analysis.rs owns the shared graph storage schema
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs dispatches public graph commands
downstream implementation ../../tools/bin/agent-canon provides the stable bootstrap CLI for public graph commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph_client.rs provides the native typed graph client API
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs exports tracked-source dependency review inputs
downstream design ../structured-analysis/graph-dsl.md maps dependency manifest evidence into Graph DSL Core
downstream design ../structured-analysis/dependency-header-analysis.md maps manifest graph evidence into structured analysis
@dependency-end
-->

このメモは、明示的な dependency analysis で使う任意の manifest block の文法を定義します。
通常の file 編集・追加・PR では manifest block を要求しません。選択された analysis では、既存注釈から agent と tool が関係 file を機械的に取得できます。
旧 `Dependency Files:` block は廃止方向です。
analysis 対象が注釈を持つ場合は `@dependency-start` / `@dependency-end` marker による line-oriented DSL を使います。

## Reader Map

Use this DSL and review contract for selected dependency analysis, not as a prerequisite for ordinary edits or PRs.

## Goals

Resolve upstream reading context and downstream validation targets from relative paths, derive deterministic graph evidence and responsibility-bounded edit candidates, and check relation consistency, cycles and implementation/design alignment.

## Non-Goals

No all-source parser, handwritten transitive closure, universal artifact manifest, or subagent-concurrency change.

## APT Package Version Selection

Exact `apt-package.version` pins install/verify. If omitted, install the distribution's unversioned candidate, record `dpkg-query`'s actual `resolved_package_version` and verify live state against it, not tomorrow's index. Pin when required by the record owner: apt repository, NPM, PIPX, release assets, Rust or third-party compatibility.

## Mounted Developer Tool Dependencies

Project-owned direct editor/LSP tools keep the manifest verification contract; AgentCanon neither starts nor proxies language servers.

- `apt-repository` requires suite/components. For `repository_packages_sha256`, derive the uncompressed Packages URL from source, suite, one component and exact platform; check bytes before accepting source/package. Missing URL, failed download, hash, signed source or executable/version drift is a typed failure. Verify Rust `rust-src` as a component without a separate executable probe.
- `platforms` selects the record set. Reject unresolved providers after filtering. Singular `platform` is a strict pin. Immutable apt artifacts require both `repository_package_url` (HTTPS `.deb`) and `repository_package_sha256` (64 hex). Update signed source/key, fetch into safe temporary storage, verify then install the local file. Receipts keep Packages index and immutable artifact identities separate; drift invalidates them.
- `VerifiedExecutable(record_id, manifest_version, executable, absolute_path, record_fingerprint, plan_fingerprint, verification_output)` and `resolve_verified_executable(workspace, vendor_root, receipts, record_id, executable)` validate exact record, receipt/fingerprints/provider binding, live installer verification and method-specific absolute path/output readback. Any mismatch fails closed. npm binds `pyright` and `pyright-langserver` to one package; apt verifies lexical and resolved paths for declared `executable_owner_packages` via `dpkg-query --listfiles`; Rust binds the pinned `rust-analyzer` path. Ambient PATH/which is not authority.

## Explicit Dependency Analysis Route

[Source-owned validation](source-owned-dependency-validation.md) owns authority and runtime separation. When selected, `run_repo_dependency_review.sh` uses tracked source alone. Ordinary PR/CI runs require no dependency-header check or graph receipt. Persisted graph `build|status|query|context` is explicit; the wrapper's `--ensure-graph` exits after its own status/build route.

## Manifest Block

When selected for analysis, each optional source manifest uses the following common DSL inside the native file comment near its start:

```text
@dependency-start
contract <registered-kind>
responsibility <role statement...>
<direction> <kind> <relative-path> <reason...>
@dependency-end
```

Exactly one `contract` and `responsibility` describe the file, not graph edges. For each real relation, add a row with `upstream` or `downstream`, a registered relation kind, a target relative to the declaring file and a short fourth-and-later-field reason. No placeholder/none rows. Normalize bare or `./` paths from the declaring parent; absolute/escaping inputs report `target-absolute` / `target-escapes-root`. Check isolation against incoming/outgoing full topology. References are not prerequisites, and indexes, mirrors and arbitrary Docker/CI files do not qualify as dependencies without an actual assumption.

## Dependency Kinds

| Kind | Declared meaning |
| --- | --- |
| `design` | Governing specification, policy, workflow, schema or design |
| `implementation` | Code, runtime consumer, generated views or tests |
| `environment` | Actual Docker/CI/dependency/lock/tool/runtime assumptions |
| `reference` | Resolvable non-authorizing evidence, exposed as `evidence_paths`, never `parent_paths`, ordering or design authority |

A `reference` accepts `upstream` or `downstream` and must resolve to an existing repository-contained target. Missing/absolute/escaping paths and unknown directions or kinds fail as usual; no `memo`, `citation` or `report` aliases.

Changing relation kinds requires coordinated parser, tool, documentation and explicit analysis changes. File contract kinds such as `test`, `report`, `review` and `reference` are a different registry.

## Contract Kinds

Read `contract` and `responsibility` to locate the file owner. Only `allowed_kinds` in `documents/design/dependency-contract-kinds.toml` are accepted. Update registry, checker and review route together when adding a kind.

## Comment Wrapping

The marker and DSL are language independent. Use the file's native comments (`<!-- ... -->`, `#`, or `/* ... */`) within the first **80** lines after any front matter, title, shebang or encoding declaration. The scanner removes comment prefixes; strict JSON and other commentless files are classified separately. Changing the scan range changes the tool/caller contract.

## Upstream And Downstream Graphs

Upstream reads prerequisites; downstream reads consumers. For order/cycles, `A downstream B` and `B upstream A` normalize to one edge `A -> B`. Preserve kind and source provenance in declaration/TSV output. `reference` is visible but not ordered; design, implementation and environment edges can participate in the same cycle.

## Explicit Graph Analysis Artifact

Only `dependency_manifest.rs::ManifestParser` parses complete files. `agent-canon graph build` captures the parent-profile source and typed diagnostic evidence and atomically publishes parent-owned `.agent-canon/knowledge-graph/graph.sqlite`. Runtime evidence is optional: missing `reports/agents/.active_run` or absent runtime-event certificate yields source-only `runtime_evidence=null`; a present certificate and latest committed receipt must validate uniquely, with matching source and no missing/malformed/uncertain evidence.

`status`, `query` and `context` are read-only without build or source fallback. Current-tree status derives producer and manifest identities; trusted-base readback reuses the exact typed producer/base manifest from build and verifies new HEAD/source/input fingerprints before classification. Freshness binds parent HEAD, dirty fingerprint, source snapshot, producer hashes, schema/versions and `default`/`parent` profile. Incomplete graphs may be inspected but do not authorize query/context. Only explicit `--ensure-graph` may admit one build and status readback on its typed stale case; unavailable/invalid/incomplete state, mismatches, corruption or failed/non-fresh build/readback fail closed. Source review requires no such receipt.

The periodic dashboard producer, not PR/push/manual-dispatch consumers, owns one scheduled source-root-resolved build, lock, staging, atomic rename and durability. Its cron stays with that producer. Require fresh exit-0 build, then fresh exit-0 status with persisted HEAD/source/input/producer readback.

Snapshot/fingerprint share one `symlink_metadata` byte/mode reader. Regular files use `fs::read` and `100644`; symlinks (including broken links with readable metadata) use raw Unix `read_link` target bytes and `120000`, without traversal, lossy conversion or speculative non-Unix fallback. Missing uses empty bytes and `exists=false`; fingerprint joins path, exists, mode and byte hash.

[JSON graph interface](../../agents/canonical/CLI_ENTRYPOINTS.md): use `--all --relation dependency --direction both --depth 0` for the full dependency response. Keep stable fact IDs, source spans, producer, evidence reference, authority and detail; Python uses `GraphClient` / `GraphResponse.dependency_facts`, shell uses fixed arguments. Build a single `nodes[].id -> nodes[].path` map for from/to; unresolved endpoints fail, with no prefix stripping, payload selector fallback or header reparsing.

`dependency_graph.tsv` is a sorted/deduplicated declared-edge projection with header `direction<TAB>kind<TAB>source<TAB>target`. Directions are upstream/downstream, kinds registered, paths normalized/repo-relative. A supplied `--graph-tsv` renders only and does not establish validation. Code definitions/references stay in the separate project SCIP index, never built/mirrored here. GitHub Issues are external references, not sources or manifest owners; repository-qualified refs are allowed, and private offline packets store only locator/digest under `agent-canon-log`.

### Executable finite-set contract

For source state `S` and public `p=default`, publish sorted sets in `metadata.mathematical_contract`:

| Symbol | Meaning |
| --- | --- |
| `P(S)`, `X(S)`, `U(S)` | Candidate, excluded and eligible sources; `P=U union X`, `U intersect X=empty` |
| `D`, `R` | Canonical declaration IDs and accepted explicit producer relations; inferred edges are not in R |
| `G`, `Vp` | Store's semantic nodes/declarations/relations/diagnostics and profile view; `Vp subset G`, default `Vp=G` |
| `X_R(S,p)`, `Unresolved(S,p)`, `Ambiguous(S,p)`, `Uncovered(S,p)` | Typed diagnostic IDs; fresh iff the latter three are empty; otherwise valid state is incomplete |

Validate total `source_identity:U(S)->V(G)`, `relation_endpoints:(R union reverse(R))->V(G)^2` and `reverse_projection:R->reverse(R)` with those exact domains. Closed `RelationKind`, two existing endpoints, one authoritative producer and nonempty evidence are mandatory. Excluded sources never become an identity/endpoint. Every `r in R` has exactly one `reverse:r` with swapped endpoints, same kind/evidence and `inferred=true`; no other inferred edges.

For seed `s`, type `k`, direction `a` and depth `d`, iterate from empty on `powerset(V(G) x {0..d})`:

$$
F(C) = {(s,0)} union C union
       {(v,n+1) | (u,n) in C, n < d, and a k-typed edge permits u -> v}
$$

Leastness requires fixed-point equality under another step and a typed depth-`n-1` predecessor for each non-seed. No limits replace completeness. Seeded `query --path` uses matching paths at zero, follows actual `from`/`to` according to incoming/outgoing/both, and emits `minimum_depth`. `--all` projects all without path-relative depth.

`input_fingerprint` binds snapshot/schema/profile and authoritative producer identity/content. Optional dashboard observations bind producer ID/version for freshness and exact payload to producer artifact and `graph_fingerprint`; new hook activity does not stale that view, and context returns the exact captured snapshot. Absence binds a source-only term. Status rehashes persisted records; changed node/edge/diagnostic/producer/witness is invalid.

Publish `T(old,candidate)` only after candidate schema, finite sets, relation, fingerprint and integration checks, atomic rename and directory sync. On producer/write/validation/rename/sync failure, retain old existence/hash and roll back a renamed candidate if sync failed. Failure-seam tests compare bytes/hashes, not timing/retries. Explicit cycle debt review can render the same query via `--cycle-report-only --report-dir <dir>`; other findings remain blocking.

## Responsibility-First Search-To-Edit-Scope Expansion

Run bounded search after identifying relevant owners, then provide hits via `run_repo_dependency_review.sh --search-hits-file <file> --report-dir <dir>`. `dependency_edit_scope.txt` emits stable `DEPENDENCY_EDIT_SCOPE_PATH`: `search_hit`, `declared_upstream/downstream`, `incoming_upstream/downstream`, `directory_related_upstream/downstream` (one endpoint under the directory). Cite hits, candidates and intentional exclusions when using it in an Issue.

## Bidirectional Consistency

For selected strict validation, A's downstream edge to B needs B's upstream edge to A with the same kind (and conversely). Compare the inverse declaration sets and report missing or mismatched kind by file-relative path.

## Isolated Manifests

A file with a dependency manifest must appear in the graph as either a source or a target.
If it appears in neither position in the full source topology, the explicit
graph review reports an isolated manifest. Selected review must not discard
incoming edges declared by unselected files before this check. Repair an actual
missing prerequisite or consumer declaration when supported by source evidence;
do not invent a canon, index, or environment dependency just to silence a finding.

## Self Reference And Cycles

Self-edge is an error even in report-only mode; check a generated-view canonicalization separately from a source self-edge. On the full normalized graph, compute deterministic SCCs; cyclic means size >1 or self-edge. Explicit paths override changed scope and filter complete components by intersection, not input topology. Empty changed scope reports none; declarations stay scoped to declaring files. Cycles fail by default; `--cycle-report-only` prints `DEPENDENCY_GRAPH_CYCLES=report_only`, leaving parsing, projection, isolation and self-edge failures blocking. This is explicit analysis, not an always-on gate.

## Tool Split

Manifest tools consume declared header facts, not source symbol/call edges. Standard SCIP indexers and project LSP tools own code queries; unsupported/unindexed does not imply no references.

| Tool | Source analysis responsibility |
| --- | --- |
| `scan_dependency_headers.sh` | Scan declared, changed or tracked paths; annotation gaps are report-only by default. |
| `check_dependency_header_format.sh` | Validate a single registered contract/responsibility and header syntax. `--allow-frontmatter` is compatibility, not extra parsing. No graph runtime. |
| `check_dependency_graph.sh` | Consume native source facts, fail isolated/self/cyclic manifests, list relevant declarations; deterministic `--graph-tsv`; `--edit-scope`, `--edit-scope-changed`, `--search-hits-file`; optional `--check-bidirectional`. Shell may project rows but not parse headers, rebuild facts or open SQLite. |
| `run_repo_dependency_review.sh` | Orchestrate scan/format/relation/cycle/TSV/DOT/edit scope; `--fail-missing` only for selected strict audits; `--explain-missing` owner output; pass through `--allow-frontmatter`, `--check-bidirectional`; `--list-changed-dependencies` for review. `--report-dir` writes `dependency_graph.tsv`, and with search hits, `dependency_edit_scope.txt`. |

Template `make dependency-review-surfaces` selects strict source review of parent and `vendor/agent-canon`; only explicit `--ensure-graph` prepares graph runtime.

## Usage Boundary

Annotation gaps are not a blocker for ordinary edits, additions or PRs. Explicit analysis does not imply a migration or CI gate.

## Open Design Questions

- Whether explicitly reviewed cycle debt needs any policy beyond report-only review
- Whether closure output should be ordered by graph distance, kind, or stable path sort
