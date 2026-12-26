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

Start with the question the text should answer. Follow its conclusion back
through the reasoning to the assumptions and cited passages. Identify where a
reader needs a definition, a supporting fact or a missing inference. Give the
location, the effect on the conclusion and the evidence for the correction.

When the connections are easier to see as a diagram, map the verified passages
and relations in Mermaid. The [optional vocabulary](../../documents/prose-reasoning-graph/dsl-spec.md)
covers structured graph requests. Pass the relevant passages and findings to
the selected [writing or review skill](README.md#task-skill-sets).
