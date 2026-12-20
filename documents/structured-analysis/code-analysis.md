<!--
@dependency-start
contract reference
responsibility Defines code dependency analysis scope for the structured analysis package.
upstream design README.md structured analysis package index
upstream design database-design.md defines SQLite tables and DB artifact placement
upstream design ../design/dependency-manifest-design.md separates code dependency evidence from manifest graph evidence
downstream design dependency-header-analysis.md joins code evidence with report trace without merging edge semantics
@dependency-end
-->

# Code relation evidence

Use the project editor and its installed language extension for definitions and references, or the project linter or compiler directly for diagnostics. AgentCanon does not provide a language-server client.

Repository-wide references may use the upstream indexer and viewer described in [SCIP](../tools/scip_index.md). Keep references distinct from manifest edges and call edges.
