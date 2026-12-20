<!--
@dependency-start
contract skill
responsibility Selects the source evidence and renderer for code and document visualizations.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md dependency graph and function-call evidence
upstream design algorithm-flowchart.md JIT-canonical algorithm and proof-state charts
upstream design structure-refactor.md architecture and responsibility-map evidence
upstream design prose-reasoning-graph.md shared graph projection contract
upstream design html-output.md browser-readable rendering route
upstream design README.md external Skill selection and installation boundary
downstream implementation ../../.codex/personal/skills/code-visualization/SKILL.md exposes the skill to Codex.
@dependency-end
-->

## Choose a view

Start with the reader's question and source revision. Trace the relevant calls, changes, data or dependencies. Select sequence diagram for interactions, state machine for transitions, graph for dependencies, cutaway for assemblies or [result figure](result-visualize.md) for measurements.
For transitions, show trigger, condition, effect and relevant failure/recovery; distinguish observed from proposed. Use source names, directions, units and lifecycle. For assemblies verify geometry, orientation and order.

## Source Evidence Routes

Use [render-dependency-manifest-graph](../../documents/tools/render_dependency_manifest_graph.md) with existing `--graph-tsv` or default checker input; keep `--fail-on-broken` where required. Prefer Mermaid for short Markdown diagrams. Render in the delivery format and check relationships, labels, legibility and agreement with text.

## Optional providers

Use the installed provider without changing handwritten material, credentials or publication settings.

### Oh My Mermaid

Use `/omm-scan` on the affected subtree and check IDs against child directories and nested nodes against Markdown. Viewer may render active content: evaluate only isolated trusted loopback fixtures ([provider evidence](../../tests/fixtures/visualization-provider-acceptance/README.md)).

### UIGraph

Bind existing OpenAPI, SQL and diagrams in `.uigraph.yaml` and check relationships against source. Before/after flows require [Lens review](change-review.md#optional-uigraph-lens-evidence) and explicit transfer authority.
