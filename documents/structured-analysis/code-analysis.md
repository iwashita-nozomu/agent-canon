<!--
@dependency-start
contract reference
responsibility Defines code dependency analysis scope for the structured analysis package.
upstream design README.md structured analysis package index
upstream design database-design.md defines SQLite tables and DB artifact placement
upstream design ../design/dependency-manifest-design.md separates code dependency evidence from manifest graph evidence
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/scip_index.rs owns optional native SCIP index/query evidence
downstream design dependency-header-analysis.md joins code evidence with report trace without merging edge semantics
@dependency-end
-->

# Code relation evidence

Use the project editor and its installed language extension for definitions and references, or the project linter or compiler directly for diagnostics. AgentCanon does not provide a language-server client.

An explicitly selected SCIP index is separate evidence: follow [SCIP index](../tools/scip_index.md). Keep both distinct from dependency-manifest relationships. Unsupported queries and incomplete indexes do not establish absence.
