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

`apt-package` record は `version` を省略すると、declared Ubuntu
distribution の repository candidate を installer に選択させます。
Installer は version constraint なしで package を install し、`dpkg-query`
で観測した version を receipt の `resolved_package_version` に記録します。
image verification は manifest の未指定値ではなく、この receipt version と
live dpkg state を照合します。これは build ごとの実際の package 解決を記録する
契約であり、将来の repository index が同じ version を返す保証ではありません。

`apt-package` に `version` が明示される場合は引き続き exact version constraint
として install/verify します。`apt-repository`、NPM、PIPX、release asset、Rust
toolchain など、owner が version pin を要求する method では version は必須です。
第三者 artifact や compatibility が pin を必要とする dependency は明示 pin を
保持し、distribution-managed mode を代用しません。

## Mounted Developer Tool Dependencies

The project owns its editor and language-server setup. AgentCanon does not start
or proxy language-server sessions. Developer tools used directly retain the
dependency manifest's verification and failure policy.

`apt-repository` には `repository_suite` と
`repository_components` を明示します。`repository_packages_sha256` がある
record は source、suite、単一 component、`platform` から uncompressed
Packages index URL を決定し、取得 bytes の SHA-256 を source-line/apt
package の受入れ前に照合します。URL の欠落、取得失敗、digest 不一致、
署名付き source line の drift、または executable/version の drift は
warning に降格せず typed failure とします。Rust の `rust-src` は component
verification の対象ですが、独立 executable probe は持ちません。

`platforms` は shared manifest 内の record ごとの対応 OCI target を表し、
plan は現在の target に対応する record のみを選択します。別 target の
record を除いた結果、残る record がその provider に依存していれば provider
解決を失敗させます。単一の exact `platform` は選択条件ではなく strict pin の
ままです。
Immutable な apt artifact を固定する record は
`repository_package_url` と `repository_package_sha256` を必ず対で持ちます。
URL は HTTPS の `.deb`、SHA-256 は 64 桁 hex とし、installer は signed
source/key の update 後に exact URL を safe temporary path へ取得し、artifact
SHA を照合してから local-file `apt-get install` を実行します。receipt は
rolling Packages index identity と immutable artifact identity を別フィールド
として保存し、両者を混同した変更を stale receipt として拒否します。

依存 receipt の executable identity は manifest の install method が所有します。
`VerifiedExecutable(record_id, manifest_version, executable, absolute_path,
record_fingerprint, plan_fingerprint, verification_output)` と
`resolve_verified_executable(workspace, vendor_root, receipts, record_id,
executable)` が公開境界です。解決は exact record、receipt schema/fingerprint/
requested-provided binding、Installer の live verify、method-specific absolute
path、receipt の absolute path/output readback の順で行い、どれか一つでも
不一致なら fail closed とします。npm は `pyright` と
`pyright-langserver` を同一 package の bindings として保存し、apt は
`executable_owner_packages` で宣言された所有者群の lexical path と
resolved path を `/usr/bin/dpkg-query --listfiles` ownership で照合します。いずれかの
所有者が所有境界に失敗した場合は fail-closed です。Rust は pinned
toolchain の `rust-analyzer` path を保存します。ambient `PATH` や `shutil.which`
はこの境界に入りません。

## Explicit Dependency Analysis Route

[Source-owned validation](source-owned-dependency-validation.md) owns authority and runtime separation. When selected, `run_repo_dependency_review.sh` uses tracked source alone. Ordinary PR/CI runs require no dependency-header check or graph receipt. Persisted graph `build|status|query|context` is explicit; the wrapper's `--ensure-graph` exits after its own status/build route.

## Manifest Block

dependency manifest を明示的な analysis 注釈として使う場合、file の先頭付近に共通 marker を含む block を置きます。
外側は file type ごとの comment syntax を使います。
内部 DSL はすべての file type で同じです。

```text
@dependency-start
contract design
responsibility Documents this file's role so agents can identify why it exists.
upstream design ../../agents/canonical/CODEX_WORKFLOW.md workflow contract
downstream implementation ../tests/agent_tools/test_bootstrap_and_close.py verifies emitted output
@dependency-end
```

manifest block には file の契約種別を 1 line で書きます。
文法は次です。

```text
contract <registered-kind>
```

- `contract` は file が持つ契約面の分類を表します
- dependency edge ではないため graph edge にはなりません
- すべての manifest block にちょうど 1 行だけ置きます
- `<registered-kind>` は `documents/design/dependency-contract-kinds.toml` の `allowed_kinds` から選びます
- 新しい contract kind は registry、checker、review route を同じ変更で更新します

manifest block には file の責務を 1 line で書きます。
文法は次です。

```text
responsibility <role statement...>
```

- `responsibility` は file が repo 内で担う役割を 1 文で表します
- dependency edge ではないため graph edge にはなりません
- すべての manifest block にちょうど 1 行だけ置きます
- agent は file を読む前に、この行で「なぜこの file が存在するか」を把握します

1 dependency は 1 line で表します。
文法は次です。

```text
<direction> <kind> <relative-path> <reason...>
```

- `direction` は `upstream` または `downstream`
- `kind` は `design`、`implementation`、`environment`、`reference`
- `relative-path` は manifest を持つ file から見た相対 path
- `relative-path` は `./` の有無や bare sibling を問わず、宣言元 file の
  repo-relative parent から正規化します。absolute path は受理せず、root の
  外へ出る `..` も `target-absolute` / `target-escapes-root` の typed
  diagnostic として保持します
- `reason` は 4 field 目以降の短い説明

複数 file に依存する場合は、依存ごとに行を増やします。
依存がない direction は行を置きません。
空の placeholder 行や `none` 行は不要です。

孤立判定は全 source topology の outgoing / incoming edge を使います。
自分から宣言がない manifest も、他の file から実依存が宣言されていれば孤立ではありません。
`reference` の `upstream` / `downstream` は参照方向だけを記録し、実際の前提を意味しません。
それ以外の kind では `upstream` は実際の前提、`downstream` はその前提を使う consumer に限ります。
単なる索引、相互参照、生成 mirror という理由で前提へ昇格させず、孤立診断を消すための架空の anchor は追加しません。
Dockerfile や repo-local environment file は universal anchor にしません。
shared canon は派生 repo に配布されるため、environment edge はその file が本当に Docker / CI / requirements / runtime assumption に依存する場合だけ使います。

## Dependency Kinds

`design` は仕様、設計、workflow、規約、schema、ADR 的な上位判断を表します。

`implementation` は code、script、test、runtime consumer、生成元、生成先を表します。

`test` は contract kind registry の file-level contract 分類であり、
dependency relation kind ではありません。テストへの依存も
`downstream implementation` として宣言します。

`environment` は Docker、CI、requirements、lock、tool config、runtime assumption を表します。

`reference` は、memo、source record、調査ノートなどの非権威資料を参照する
evidence relation です。対象は通常の dependency target と同様に repository 内で
解決可能でなければなりません。明示的な context projection では対象を
`evidence_paths` に含めますが、`parent_paths` や prerequisite ordering には
含めず、design/contract owner として扱いません。仕様や設計判断の正本には
引き続き `design` を使います。

`reference` を含む dependency relation は、この明示的な source review / graph
analysis の入力です。通常の edit や PR の必須 header gate にはなりません。
`test`、`review`、`report` などの file-level contract 分類は、
`dependency-contract-kinds.toml` の contract kind として別に管理します。
`contract reference` も file-level 分類であり、`upstream reference` / `downstream reference`
relation の意味とは独立です。
新しい relation kind を増やす場合は、optional parser、tool、docs、および
明示的な graph-analysis instructions を同じ変更で更新します。

## Contract Kinds

contract kind は file 全体の契約面を表します。
dependency kind は edge の意味を表すため、同じ manifest 内に複数現れます。
この 2 つは別の enum です。

登録済み contract kind の正本は `documents/design/dependency-contract-kinds.toml` です。
checker は registry にない contract kind を reject します。
agent は file を読む前に `contract` と `responsibility` を読み、設計、実装、tool、skill、workflow、test、environment などのどの契約面を扱うかを固定します。

## Comment Wrapping

The marker and DSL are language independent. Use the file's native comments (`<!-- ... -->`, `#`, or `/* ... */`) within the first **80** lines after any front matter, title, shebang or encoding declaration. The scanner removes comment prefixes; strict JSON and other commentless files are classified separately. Changing the scan range changes the tool/caller contract.

## Upstream And Downstream Graphs

Upstream reads prerequisites; downstream reads consumers. For order/cycles, `A downstream B` and `B upstream A` normalize to one edge `A -> B`. Preserve kind and source provenance in declaration/TSV output. `reference` is visible but not ordered; design, implementation and environment edges can participate in the same cycle.

## Explicit Graph Analysis Artifact

`tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs::ManifestParser` is the sole
complete-file parser. `agent-canon graph build` captures its parent-profile
source snapshot and atomically publishes the parent-owned SQLite database at
`.agent-canon/knowledge-graph/graph.sqlite`. Source facts and their typed
completeness diagnostics are required for this explicit graph artifact. A
captured runtime event plus latest committed receipt is an optional producer
snapshot: when
`reports/agents/.active_run` is absent, or the pointed active run has no
captured runtime-event certificate, the same Rust builder publishes a
source-only graph with explicit `runtime_evidence=null`. The empty-run case is
an observability closeout condition, not a semantic graph prerequisite. Once a
captured certificate is present, duplicate, malformed, missing, uncertain, or
source-mismatched runtime evidence remains a fail-closed runtime boundary.
`status`, `query`, and `context` are read-only; they never rebuild or fall back
to a header scan.
Canonical current-tree consumers let `status` derive the current producer and
manifest identity. The PR selector's trusted-base readback instead repeats the
exact current producer identity and exact base-tree manifest used by its
preceding build. `status` validates those explicit typed inputs, re-probes the
base snapshot, and compares the resulting HEAD/source/input fingerprints with
the persisted integration record; a missing, changed, or substituted input
fails before diagnostic classification.

Explicit graph freshness recovery belongs only to the `--ensure-graph` route.
That route may admit one canonical build followed by status read-back under its
own typed status contract; every other stale reason, typed-unavailable status,
persisted read-back corruption, producer mismatch, incomplete or invalid
status, build failure, and non-fresh read-back fails closed. The normal source
review wrapper does not perform this recovery or treat its result as a receipt
prerequisite. The graph producer continues to own its existing lock, staging,
atomic rename, and durability read-back.

The standalone runtime dashboard workflow is the periodic producer authority,
not an ordinary graph consumer. Only its scheduled event invokes the
source-root-resolved canonical Graph CLI to run one direct `graph build`; pull
request, push, and manual-dispatch events skip that step. A fresh checkout with
no ignored graph database therefore starts from the producer rather than from
consumer status. The Graph CLI emits build exit `0` only with `status=fresh`;
that result is required before the workflow runs `graph status` readback.
Build failure and published incomplete status fail before readback. The
read-only status command must then return exit `0` and fresh while revalidating
the persisted publication, snapshot HEAD,
source/content/input fingerprints, and producer identity. The scheduled build
uses the producer's existing lock, staging, atomic rename, and durability
contract. Its cron value remains owned only by that workflow.

source snapshot の候補 path は、解決先の内容ではなく候補 path 自体の
filesystem object を読む。`dependency_manifest.rs` の単一 source-path
byte/mode reader は対象を `symlink_metadata` で判定し、regular file では
`fs::read` の bytes と mode `100644` を返す。symlink では `read_link` が
返すリンク先表現の raw bytes（対応する Unix の `OsStrExt::as_bytes`）と
mode `120000` を返し、target が directory であってもその内容へ展開しない。
`to_string_lossy` や推測による非 Unix fallback は使わない。missing path は
従来契約どおり空 bytes と `exists=false` で扱う。broken symlink は
`symlink_metadata` が取得できる限り path 自体が存在するため `exists=true` とし、
symlink の target 表現を identity/hash の入力にする。

source fingerprint の各 identity 行は path、exists、file mode、source bytes の
hash を結合する。したがって、同じ bytes `foo` を持つ regular file (`100644`) と
target が `foo` の symlink (`120000`) は異なる fingerprint になる。

この reader は source fingerprint と snapshot capture の双方から共有し、
各経路が symlink / regular file / missing の読み方を二重実装しない。

The canonical machine interface is the four JSON graph operations documented
in [agents/canonical/CLI_ENTRYPOINTS.md](../../agents/canonical/CLI_ENTRYPOINTS.md). A dependency query uses
`--all --relation dependency --direction both --depth 0` and preserves stable
fact IDs, source spans, producer, evidence reference, authority, and the
dependency detail. Python consumers use `GraphClient` and
`GraphResponse.dependency_facts`; shell consumers invoke the same executable
with fixed arguments.

dependency fact の `from` / `to` は stable node ID です。現行の source node ID は
`node:source:<path>` ですが、consumer は文字列 prefix を除去して path を作ってはいけません。
`nodes[]` の `id` と `path` の対応を正本とし、`nodes[].id -> nodes[].path` の map を一度作って
endpoint ID を repo-relative path へ解決します。optional な `payload.from_selector` /
`payload.to_selector`、文字列加工、header の再 parse などの fallback には依存しません。
`nodes[]` で endpoint を解決できない場合は、空の endpoint を含む projection を黙認せず、
consumer が checker failure として明示診断します。

`dependency_graph.tsv` is the deterministic review projection generated by
`check_dependency_graph.sh`. The renderer also accepts an existing TSV through
`--graph-tsv` as rendering input; a supplied TSV does not establish that source
dependency manifests pass validation.

The first row is a header and every following row has exactly four tab-separated fields:

```text
direction<TAB>kind<TAB>source<TAB>target
upstream<TAB>design<TAB>documents/example.md<TAB>README.md
downstream<TAB>implementation<TAB>tools/example.py<TAB>tests/tools/test_example.py
```

- `direction` is `upstream` or `downstream`
- `kind` is one of the manifest dependency kinds
- `source` and `target` are repo-relative normalized paths
- rows are sorted and de-duplicated before writing

This dependency graph contains declared header facts only. SCIP code
definitions/references remain a separate evidence source: consult the project indexer directly; the standard `index.scip` artifact is not mirrored. The dependency graph build does not invoke a code indexer.

Completeness is explicit. Unresolved targets, ambiguous bindings, uncovered
eligible sources, and excluded sources are persisted as typed sets. A published
incomplete graph is inspectable through status but cannot authorize query or
context evidence. Freshness binds parent HEAD, dirty fingerprint, source
snapshot, producer hashes, profile pair `default`/`parent`, schema, and tool
versions; stale state is reported and never silently rebuilt.

GitHub Issue records are external authority and are not traversed as source
documents or dependency-header owners. Repository-qualified URLs/numbers may
be cited by active canon, while private offline packets contain only locator
and digest metadata under `agent-canon-log`.

### Executable finite-set contract

For one captured source/producer state `S` and public profile `p=default`, graph
build constructs named finite sets rather than inferring completeness from row
counts:

- `P(S)` is the snapshot candidate-source set, `X(S)` is the set of explicit
  source exclusions, and `U(S)=P(S)\X(S)` is the eligible source set.
- `D` is the canonical `ManifestParser` declaration-ID set. `R` is the set of
  accepted explicit producer relation IDs. Inferred relations are not members
  of `R`.
- `G` is the set of semantic node, declaration, explicit/projection relation,
  and diagnostic members represented by the Graph DSL store. `Vp` is the
  default profile projection of `G`.
- `X_R(S,p)`, `Unresolved(S,p)`, `Ambiguous(S,p)`, and `Uncovered(S,p)` are
  explicit diagnostic-ID sets. A fresh profile requires all three latter sets
  to be empty; a structurally valid nonempty result is `incomplete`.

The candidate stores these exact sorted sets in
`metadata.mathematical_contract`, together with typed functions
`source_identity:U(S)->V(G)`, `relation_endpoints:(R union reverse(R))->V(G)^2`,
and `reverse_projection:R->reverse(R)`. Candidate validation directly decides
the following equalities and totality conditions:

$$
P(S) = U(S) union X(S)
U(S) intersect X(S) = empty
domain(source_identity) = U(S)
domain(reverse_projection) = R
Vp subset G and, for default, Vp = G
Unresolved(S,p) = Ambiguous(S,p) = Uncovered(S,p) = empty  iff  status=fresh
$$

Every relation kind is parsed through the closed `RelationKind` registry. Each
accepted relation has two existing endpoint IDs, one authoritative producer
artifact, and a nonempty evidence reference. Exclusion dominance forbids a
member of `X(S)` from becoming a source identity or relation endpoint. Every
`r in R` has exactly one `reverse:r`, with swapped endpoints, the same typed
kind and evidence reference, and `inferred=true`; no other inferred relation is
accepted.

For a seed `s`, relation selector `k`, direction `a`, and requested depth `d`,
query uses the monotone operator on the finite lattice
`powerset(V(G) x {0..d})`:

$$
F(C) = {(s,0)} union C union
       {(v,n+1) | (u,n) in C, n < d, and a k-typed edge permits u -> v}
$$

It iterates from the empty set until equality and returns the minimum depth for
each member of `mu F`. Validation applies `F` once more to decide fixed-point
equality and requires a typed predecessor at depth `n-1` for every non-seed
member; closure and generatedness together decide leastness. Direction, depth,
or result-size thresholds are not completeness substitutes.

For a seeded `query --path <path>` response without `--all`, nodes whose path
matches the seed start at depth zero. `direction` selects traversal over the
fact's `from`/`to` endpoints (`outgoing`, `incoming`, or `both`); `depth` is the
maximum number of traversed relations. Each returned node carries its minimum
distance as `minimum_depth`. The existing `query --all` route remains an
unseeded full graph projection and does not assign path-relative depths.

`input_fingerprint` binds the source snapshot, schema/profile pair, and
authoritative producer identities/content. Runtime-dashboard rows are a
non-authorizing observation projection: when present, its immutable producer
ID/version is an input-freshness term, while its exact captured payload hash
remains in the producer artifact and `graph_fingerprint`. Runtime absence is
an explicit source-only fingerprint term rather than an incomplete graph.
New hook activity therefore does not make graph observation self-invalidating,
and context still returns the exact runtime snapshot bound to that graph
fingerprint when one exists. Persisted logical records are rehashed on status;
modifying a node, relation, diagnostic, producer record, or mathematical
witness yields `invalid`.

Publication is the state transition `T(old,candidate)`. The transition reaches
`new` only after candidate schema, finite-set, relation, fingerprint, and
integration validation and an atomic rename plus directory sync. Producer,
write, validation, rename, or sync failure returns an error and requires the
durable target's existence/content hash to equal `old`; sync failure rolls the
renamed candidate back before returning. The executable failure-seam tests
compare bytes/hashes, not retry counts or timing heuristics.

When a repo has known graph-cycle debt, PR gates may run
`run_repo_dependency_review.sh --cycle-report-only --report-dir <dir>` and
publish `render-dependency-manifest-graph` output from the same canonical
graph query.
This keeps missing/invalid/self-reference findings blocking while making cycles
visible as review debt instead of silently blocking unrelated PR work.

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
