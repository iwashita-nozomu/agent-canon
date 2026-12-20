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

Identify the reader's question and the source revision. Trace the relevant
calls, state changes, data or dependencies. Match the view to the relationship:
a sequence diagram for interactions, a state machine for transitions, a graph
for dependencies, or a cutaway for physical assembly. Use [result figures](result-visualize.md)
for measurements.

For state transitions, label the triggering event, condition and effect.
Show failure and recovery paths that affect the conclusion. Distinguish
observed behavior from proposed design. Use the existing definitions for
names, direction, units and lifecycle. For physical views, verify part
geometry, orientation and assembly order against the source.

## Source Evidence Routes

For dependency diagrams, use [render-dependency-manifest-graph](../../documents/tools/render_dependency_manifest_graph.md)
with `--graph-tsv` for existing checker TSV or the default checker input.
Preserve `--fail-on-broken` when required. Prefer Mermaid for compact
Markdown diagrams. Render in the
delivery format and verify relationships, labels, legibility and agreement
with the surrounding text.

## Optional providers

Use the installed provider for the requested view. Keep handwritten material,
credentials and user-controlled publication settings intact.

### Oh My Mermaid

For a perspective tree, use `/omm-scan` on the affected subtree. Align node
IDs with child directories. Check nested nodes against the Markdown source.
Keep viewer evaluation on trusted, isolated loopback fixtures because the
viewer can render active content. See [provider evidence](../../tests/fixtures/visualization-provider-acceptance/README.md).

### UIGraph

For a service catalog, connect existing OpenAPI, SQL and diagram sources via
`.uigraph.yaml`. Check generated relationships against the implementation.
For before/after flows, use [Lens review](change-review.md#optional-uigraph-lens-evidence)
with explicit transfer authority.
