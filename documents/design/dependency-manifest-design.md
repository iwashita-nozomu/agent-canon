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
downstream implementation ../../tests/agent_tools/test_check_dependency_headers.py verifies the native manifest checker CLI
downstream implementation ../../tests/agent_tools/test_dependency_manifest_tools.py verifies manifest shell tools
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest.rs owns the sole complete-file manifest parser and source snapshot
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs dispatches public graph commands
downstream implementation ../../tools/bin/agent-canon provides the stable bootstrap CLI for public graph commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph_client.rs provides the native typed graph client API
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/source_dependency_graph.rs exports tracked-source dependency review inputs
downstream design ../structured-analysis/graph-dsl.md maps dependency manifest evidence into Graph DSL Core
@dependency-end
-->

このメモは、明示的な dependency analysis で使う任意の manifest block の文法を定義します。
通常の file 編集・追加・PR では manifest block を要求しません。選択された analysis では、既存注釈から agent と tool が関係 file を機械的に取得できます。
旧 `Dependency Files:` block は廃止方向です。
analysis 対象が注釈を持つ場合は `@dependency-start` / `@dependency-end` marker による line-oriented DSL を使います。

## Reader Map

Use this design when explicitly analyzing existing dependency annotations: it
defines their syntax, graph projections, and validation behavior. It does not
make annotations a prerequisite for ordinary edits, additions, or PRs. Read
Goals, Non-Goals, and the evidence contract first; then use Manifest Block,
Dependency Kinds, Contract Kinds, and Comment Wrapping when an analysis
annotation is deliberately authored.

## Goals

- 変更前に読むべき upstream context を、file から相対 path で取得できる
- 変更後に確認すべき downstream context を、file から相対 path で取得できる
- human reviewer、agent、selected analysis tool が既存 annotation を読む
- Bash / awk で高速に scan と format check ができる
- graph-level の双方向整合、自己参照、循環、closure を tool で検証できる
- graph-level の孤立 manifest を tool で検証できる
- dependency header check から repo-wide の machine-readable graph artifact を自動生成できる
- responsibility-based search と bounded text search の hit file から、依存 graph を辿った edit-scope candidate を自動生成できる
- design document の implementation-backed claim、implicit DSL / standard-form assumption、parent-doc alignment を dependency graph から検証できる
- code、docs、workflow、test、environment file に任意 annotation を付けて分析できる

## Non-Goals

- YAML / JSON の完全 parser を作らない
- 推移依存を各 file に手書きしない
- すべての generated / binary artifact を同じ manifest で管理しない
- write-capable subagent の並列数を増やすための設計ではない

## Environment Dependencies

Projects own their package manifests and installation. Use standard package
managers and upstream tools; record required version pins and artifact identity
in the owning build configuration. Verify official release checksums or package
signatures when required. A dependency annotation is not an installation plan.
The AgentCanon CLI uses rustup and Cargo.lock.

## Explicit Dependency Analysis Route

Dependency-manifest analysis is source-owned and does not require a persisted
graph runtime. This document owns the manifest DSL, relation semantics,
contract kinds, changed-scope selection, and source-derived projections.

When explicitly selected, `run_repo_dependency_review.sh` runs source scan,
format, relation/cycle, and TSV/DOT projection checks for dependency analysis.
Ordinary PR and CI validation do not require dependency-header receipts. Explicit analysis reads tracked sources directly.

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

内部 marker と DSL は全 file type 共通です。
外側 comment syntax だけを file type に合わせます。
manifest block は、選択した scanner が読める file 冒頭付近に置きます。
必要な YAML frontmatter、H1 title、shebang、encoding comment の後に配置できます。
現行の `check-dependency-headers` native command と shell tool 群は先頭 80 行を読みます。
この値は現行 scanner の入力範囲です。範囲を変えるときは tool と caller の入力契約を合わせて更新します。

Markdown:

```markdown
<!--
@dependency-start
contract design
upstream design ../../agents/canonical/CODEX_WORKFLOW.md workflow contract
responsibility Provides a Python helper entrypoint for agent run bootstrap.
@dependency-end
-->
```

Python / shell / TOML:

```python
# @dependency-start
# contract tool
# responsibility Implements one repository tool or runtime helper.
# downstream implementation ../tests/agent_tools/test_bootstrap_and_close.py verifies CLI behavior
# @dependency-end
```

C-like languages:

```c
/*
@dependency-start
contract implementation
responsibility Defines a C or C++ source/header surface and its edit context.
upstream design ../include/public_api.h public API contract
downstream implementation ../tests/test_public_api.cpp validates API behavior
@dependency-end
*/
```

Line comments are allowed because TOML, shell, Python, and many config formats do not have a native multiline comment.
The canonical parser must ignore common comment prefixes before reading each manifest line.
Commentless formats such as strict JSON are classified separately by the scan tool; they do not define the common path.

## Upstream And Downstream Graphs

The declaration views serve different context queries: upstream identifies a
file's prerequisites; downstream identifies its consumers. Read-time closure may
keep those views separate, but cycle validation uses one prerequisite ordering:

```text
A downstream B  =>  A -> B
B upstream A    =>  A -> B
```

The two declarations coalesce to one edge, not a two-node cycle. Kind and source
provenance remain in the existing declaration/TSV output. `reference` relations
remain visible there but do not assert prerequisite ordering and are excluded
from cycle detection. A prerequisite cycle may cross direction spellings and
the `design`, `implementation`, and `environment` kinds.

## Source-Derived Analysis

The native `graph-client query` and `graph-client context` read source facts directly. A dependency query uses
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
definitions/references remain a separate evidence source: consult the project indexer directly; the standard `index.scip` artifact is not mirrored. The source dependency projection does not invoke a code indexer.

GitHub Issue records are external authority and are not traversed as source
documents or dependency-header owners. Repository-qualified URLs/numbers may
be cited by active canon, while private offline packets contain only locator
and digest metadata under `agent-canon-log`.

When a repo has known graph-cycle debt, PR gates may run
`run_repo_dependency_review.sh --cycle-report-only --report-dir <dir>` and
keep the checker TSV and use [optional views](../tools/render_dependency_manifest_graph.md) for inspection.
This keeps missing/invalid/self-reference findings blocking while making cycles
visible as review debt instead of silently blocking unrelated PR work.

## Responsibility-First Search-To-Edit-Scope Expansion

Repo-wide search starts with the applicable ownership documents and must feed
dependency triage instead of stopping at raw text-search hits. When the responsibility
pass and bounded text search find relevant files or folders, pass those hit
paths to the graph checker:

```bash
git grep -l "search phrase" -- <responsibility-scoped dirs> > reports/search_hits.txt
bash tools/analysis/dependencies/run_repo_dependency_review.sh \
  --report-dir reports/dependency-review \
  --search-hits-file reports/search_hits.txt
```

The generated `dependency_edit_scope.txt` contains stable `DEPENDENCY_EDIT_SCOPE_PATH` lines.
The roles have the following meaning:

- `search_hit`: the file or folder that matched text search
- `declared_upstream` / `declared_downstream`: a dependency declared by the hit file
- `incoming_upstream` / `incoming_downstream`: another file that points at the hit file
- `directory_related_upstream` / `directory_related_downstream`: an edge whose source or target lives under the hit directory

Issue files should cite this output when deciding which files need edits.
A finding is too coarse if it only says "update docs" without listing hit files, dependency candidates, and intentionally excluded candidates.

## Bidirectional Consistency

Bidirectional consistency is a graph-level validation, not a hand-maintained prose rule.

If file A declares:

```text
downstream implementation ../b.py B consumes A
```

then file B must declare the matching reverse edge:

```text
upstream implementation ../a.py A is consumed by B
```

The same rule applies in the other direction.
Kind must match unless a later design explicitly allows cross-kind reverse edges.

The graph checker compares the downstream edge set with the inverse upstream edge set.
It should report missing reverse edges and kind mismatches with file-relative diagnostics.

## Isolated Manifests

A file with a dependency manifest must appear in the graph as either a source or a target.
If it appears in neither position in the full source topology, the explicit
graph review reports an isolated manifest. Selected review must not discard
incoming edges declared by unselected files before this check. Repair an actual
missing prerequisite or consumer declaration when supported by source evidence;
do not invent a canon, index, or environment dependency just to silence a finding.

## Self Reference And Cycles

Self reference remains a graph-level error, including in `--cycle-report-only`.
Canonicalizing a generated view can expose a self edge; investigation must
separate that declaration from a genuine source self-dependency rather than
silently dropping either one.

`check_dependency_graph.sh` computes all strongly connected components (SCCs)
over the full, normalized source topology. A component is cyclic if it contains
more than one node or a self edge. Full review reports every cyclic component
once, in deterministic order. Explicit selected paths or `--changed` restrict
only the reported components to those containing a selected node, not the edges
used to compute SCCs. An empty changed set reports no cycles; a reachable but
unselected component is not a selected finding. Explicit paths take precedence
over changed scope. Declaration output remains scoped to its declaring files.

Cycles fail by default. `--cycle-report-only` emits
`DEPENDENCY_GRAPH_CYCLES=report_only` without making cycle findings blocking;
parse, projection, isolation, and self-reference failures retain their existing
failure semantics. No additional always-on gate is introduced, and retiring
mandatory headers/gates under Issue #1228 remains independent of this correction.

Example: A `downstream` B plus B `upstream` A is one valid ordering edge.
Example: A `downstream` B, C `upstream` B, and C `downstream` A form one cycle,
even when only A is selected and B/C are unchanged.

## Tool Split

Code dependency evidence remains separate from dependency-manifest validation.
Upstream indexers write the standard SCIP artifact directly. Point LSP diagnostics belong to the project editor or language tools.
The manifest tools read only `@dependency-start` / `@dependency-end` blocks.
Keep the evidence meanings separate: SCIP records indexed symbol occurrences,
while header dependency evidence answers which design, implementation,
environment, and test context must be read. References are not call edges, and
an unsupported or unindexed target is not evidence of no references.

### `scan_dependency_headers.sh`

Responsibilities:

- parse tracked `@dependency-start` / `@dependency-end` source blocks
- select caller-requested, changed, or tracked paths without deriving facts
- report existing annotations and missing annotations within an explicitly
  selected analysis scope
- keep missing annotations report-only by default; ordinary edits and PRs do
  not activate this scanner

### `check_dependency_header_format.sh`

Responsibilities:

- parse each selected source block and validate one registered contract and one
  responsibility line
- map missing or malformed source evidence to the existing pass/fail output
- accept `--allow-frontmatter` as a compatibility flag without interpreting text

The source parser and contract registry own syntax, target, and completeness
validation. This shell owns no persisted graph state or runtime status.

### `check_dependency_graph.sh`

Responsibilities:

- consume source-derived dependency projections from the native source graph owner
- filter explicit dependency facts and project their typed detail
- fail manifest files that are isolated from the edge graph
- validate self reference
- detect all cyclic SCCs in the normalized full source topology, then apply review scope
- list every manifest edge declared by, or pointing at, focused changed files
- print upstream and downstream related surfaces for changed files
- emit a deterministic review-only TSV projection with `--graph-tsv`
- expand text-search hits into edit-scope candidates with `--edit-scope`, `--edit-scope-changed`, or `--search-hits-file`
- with `--check-bidirectional`, validate bidirectional consistency and kind match on reverse edges

When explicitly invoked, default graph validation rejects isolated manifests,
self reference, and cycles. Bidirectional consistency is an optional stricter
check over declared reverse edges; it does not impose repository-wide annotation
coverage.

The shell may use `jq`, `awk`, and `sort` to project canonical query rows. It
cannot read source headers, rebuild graph facts, or open SQLite.

### `run_repo_dependency_review.sh`

Responsibilities:

- run source scan, format, relation/cycle, TSV/DOT, and edit-scope projections
- keep the normal route independent of graph executable and persisted database
- keep missing manifests report-only by default; ordinary edits and PRs do not
  require repository-wide manifest coverage
- offer `--fail-missing` for a user-selected strict coverage audit; ordinary
  edits and PRs do not use it
- offer `--explain-missing` for owner-classified missing-header repair output
- accept `--allow-frontmatter` and pass it to the manifest tools for
  policy-explicit analysis callers
- pass `--check-bidirectional` through to graph validation when strict reverse-edge review is requested
- offer `--list-changed-dependencies` so checkpoint review can hand reviewers every surface that changed files declare or are referenced by
- automatically write `dependency_graph.tsv` when `--report-dir` is set
- accept `--search-hits-file` and write `dependency_edit_scope.txt` when `--report-dir` is set

Template repos expose `make dependency-review-surfaces` to run an explicit
strict review against both the parent root view and `vendor/agent-canon` source
tree. Source dependency review is independent of archived evidence.

## Usage Boundary

Dependency annotations remain available for explicitly selected analysis.
Their absence is not a blocker for ordinary file edits, additions, or PRs, and
the standard validation route does not ask writers to add them. The optional
scanner and graph reviewer may report annotation gaps when a user selects that
analysis contract; that does not create a repository-wide migration or PR gate.

## Open Design Questions

- Whether explicitly reviewed cycle debt needs any policy beyond report-only review
- Whether closure output should be ordered by graph distance, kind, or stable path sort
