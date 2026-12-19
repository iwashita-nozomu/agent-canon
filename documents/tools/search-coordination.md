<!--
@dependency-start
contract reference
responsibility Routes repository search requests to native text, semantic-index, catalog, dependency owners without combining their results.
upstream design ../../tools/README.md shared tool command surface
upstream design ../../tools/README.md operator-facing tool guide
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_search.rs routes explicit providers
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph_client.rs owns source-derived dependency context
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_index/mod.rs owns semantic-index search
downstream implementation ../../tests/agent_tools/test_search.py validates CLI input and provider routing
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_search_tests.rs validates in-process provider composition
@dependency-end
-->

# Repository Search

`tools/bin/agent-canon agent-search` is the public AgentCanon search entrypoint and
a thin router to existing owners. It runs only the selected providers and
returns their results separately. It does not build local cards, implement a
ranker, or combine provider scores.

The default provider is stateless Git text search. Select `semantic` explicitly
for the Rust `semantic-index`; select `tool` or `header-deps` only
when that structured property is the question. A semantic-index failure remains
a failure: search does not build an index or silently fall back to text.

## Native providers

| Provider | Owner and behavior |
| --- | --- |
| `text` | Git `grep` over the selected or default repository surfaces. This is exact text/regex matching, not relevance ranking. |
| `semantic` | Rust `tools/bin/agent-canon semantic-index search`. It reads the selected semantic-index cache and returns that owner's result and failure status. |
| `tool` | Git `grep` restricted to `tools/catalog.yaml`, the canonical tool catalog. |
| `header-deps` | `GraphClient` source-derived dependency context for the supplied source path. It does not parse dependency headers again or require a persisted graph. |

When multiple providers are explicitly selected, their result blocks remain
independent. A failure from one selected provider is reported as a failure; it
does not trigger another provider or hide successful results from the others.

## Git text and catalog queries

Git owns its native pattern semantics. An inline `--query` or `--purpose` is one
pattern. `--regex` enables Git extended-regex matching; `--word-regexp` selects
Git whole-word matching; `--case-sensitive` overrides the default
case-insensitive search. A `--query-file` is passed to Git as a native pattern
file, so separate lines are separate patterns. Search does not tokenize natural
language, infer terms, or rank paths.

`--surface` selects Git pathspecs for `text`. Without a text surface, Git searches the current repository;
`--untracked --exclude-standard -I` includes nonignored worktree files while
omitting ignored and binary content. `--exclude` is passed as an excluded Git
pathspec. `--top` maps to Git's native
per-file `--max-count` and to semantic-index `--top-k`; it is not a cross-file
ranking limit. Git regex and word-boundary flags affect only Git-backed text
and catalog searches; GraphClient and semantic-index keep their own
query contracts.

Examples:

```bash
tools/bin/agent-canon agent-search \
  --query 'dependency|graph' --regex --word-regexp --providers text --format json

tools/bin/agent-canon agent-search \
  --query-file reports/search-patterns.txt --providers text --format json

tools/bin/agent-canon agent-search \
  --query 'semantic-index' --providers tool --format json
```

Git match, no-match, and execution-error outcomes remain distinct in the
provider result. JSON output is a transport envelope with the native provider
stdout or structured payload; it does not synthesize scores or candidate
evidence from those outputs.

## Semantic, dependency, and code queries

Use the semantic owner only when semantic repository retrieval is the actual
intent and its index is available for the selected source surface:

```bash
tools/bin/agent-canon agent-search \
  --purpose 'find responsibility scope tooling' \
  --providers semantic --format json
```

Building or repairing a semantic index is a separate explicit
`tools/bin/agent-canon semantic-index build` operation. `agent-search` does not refresh an
index as a side effect. Semantic-index cache, provider, source identity, and
stale-state semantics remain owned by [Semantic Index](semantic_index.md).

Dependency context uses an exact source path rather than a natural-language
ranker:

```bash
tools/bin/agent-canon agent-search \
  --query documents/tools/search-coordination.md --providers header-deps --format json
```

## Responsibility-first use

For an implementation or review question, first use the selected workflow's
responsibility context or direct owner path. Then choose the one search property
that is still unresolved:

1. Known path, symbol spelling, literal, or error text: direct inspection or Git
   text search.
2. Broad repository meaning: semantic-index, when that owner and its cache are
   explicitly selected.
3. Tool metadata: the catalog provider or direct catalog inspection.
4. Dependency relation: source `GraphClient` context for a path.
5. Code relations: project editor definition and reference navigation.

Search results are advisory. Expand bounded source hits through the existing
dependency-analysis route before turning them into an edit scope. Do not
materialize a second index or treat provider output as a dependency proof.
