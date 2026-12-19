# prose-reasoning-graph

<!--
@dependency-start
contract skill
responsibility Reviews logical structure, claim support, and reader flow against the original text.
upstream design README.md shared skill canon index
upstream design catalog.yaml public skill family catalog
upstream design ../../documents/prose-reasoning-graph/dsl-spec.md optional relation vocabulary
downstream implementation ../../.codex/personal/skills/prose-reasoning-graph/SKILL.md exposes this skill
@dependency-end
-->

Read the source text and the cited evidence. Check the selected question
directly: claim support, missing reasoning links, definitions, or reader flow.
Use heading navigation or a scoped text search (`rg` or `git grep`) to find
locations, not to decide whether an argument is sound. Cite section or line
locations and separate verified gaps from uncertainty.

Only draw a graph when it helps answer the selected question. Write a small
Mermaid diagram or relationship list from verified passages. Keep the original
text authoritative; no generated graph, database, or handoff is required.
If a downstream writing or research skill needs the findings, pass only the
relevant passages, relationships, and open questions.
