<!--
@dependency-start
contract reference
responsibility Documents the Prose Reasoning Graph canon document set.
upstream design ../README.md AgentCanon document index
upstream design ../structured-analysis/graph-dsl.md shared vocabulary for requested graph representations
downstream design dsl-spec.md optional prose relations and Mermaid display
downstream design ../../agents/skills/prose-reasoning-graph.md skill handoff contract
@dependency-end
-->

# Prose Reasoning Graph

[Review a passage](../../agents/skills/prose-reasoning-graph.md) by tracing
its claims to their evidence. When a diagram helps, use the skill's Mermaid
route. For an explicit structured-graph request, the
[prose profile](dsl-spec.md) keeps the useful text anchors and relation names.
[Graph DSL Core](../structured-analysis/graph-dsl.md) is a compact record
vocabulary, not a storage or validation service.
