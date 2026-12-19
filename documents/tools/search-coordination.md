<!--
@dependency-start
contract reference
responsibility Routes repository search requests to native text, semantic-index, catalog, dependency owners without combining their results.
upstream design ../../tools/README.md shared tool command surface
upstream design ../../tools/README.md operator-facing tool guide
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/graph_client.rs owns source-derived dependency context
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/semantic_index/mod.rs owns semantic-index search
@dependency-end
-->

# Repository Search

Use the installed tool that owns the evidence. Run commands from the intended
checkout, and narrow the query before expanding its scope.

| Evidence | Direct command |
| --- | --- |
| Exact text in the checkout, including nonignored untracked files | `git grep --untracked --exclude-standard -I -n -i -F -e '<pattern>' -- <paths>` |
| A tool registration | `git grep -n -F -e '<tool-id>' -- tools/catalog.yaml` |
| Semantic search of an existing index | `agent-canon semantic-index search --query '<goal>' --format json` |
| Declared dependency context for a selected file | `agent-canon graph-client context --root . --path <file> --format json` |

Use `-E` instead of `-F` for a Git regular expression. A literal match is not a
call edge; use the project editor's reference navigation when symbol identity
matters. For semantic indexes and long query inputs, see [Semantic index](semantic_index.md).
A missing index or unsupported relationship is not evidence of absence.
