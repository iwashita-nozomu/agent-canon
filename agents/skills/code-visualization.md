<!--
@dependency-start
contract skill
responsibility Selects the source evidence and renderer for code and document visualizations.
upstream design ../canonical/skills.md skill canon registry
upstream design dependency-analysis.md dependency graph and function-call evidence
upstream design ../../documents/tools/formal_proof.md proof evidence for algorithm charts
upstream design refactor-loop.md architecture and responsibility-map evidence
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
upstream design html-output.md browser-readable rendering route
upstream design README.md external Skill selection and installation boundary
downstream implementation ../../.codex/personal/skills/code-visualization/SKILL.md exposes the skill to Codex.
@dependency-end
-->

## Choose a view

Show the relationship that answers the reader's question. Trace it to the source revision and distinguish actual behavior from proposed design. Use [result figures](result-visualize.md) for measurements.

## Source Evidence Routes

For dependency diagrams, use [checker evidence and Graphviz](../../documents/tools/render_dependency_manifest_graph.md). Keep checker findings and exit status separate from the picture. Verify relationships, labels and legibility in the delivery format.

### Algorithm flowcharts

Map the relevant path to the source. For JAX IR use `jax.jit(fn).lower(*args).compiler_ir(dialect="stablehlo")` in the project. Tie proof annotations to the [checked theorem](../../documents/tools/formal_proof.md#proof-evidence-contract).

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
