# AgentCanon responsibility rationale
<!--
@dependency-start
contract design
responsibility Canonical rationale and activation boundaries for reusable AgentCanon skills, gates, workflows, diagnostics, and durable issue publication.
upstream design README.md design canon index
upstream design ../conventions/software-engineering-principles.md shared engineering decision precedence
upstream design ../../PHILOSOPHY.md shared design principles
downstream design ../../agents/skills/README.md skill authoring and review entry
downstream design ../../agents/canonical/skills.md official skill authoring route
downstream design ../../agents/skills/html-output.md consumes HTML artifact-versus-serving boundary
downstream design ../../agents/skills/md-style-check.md demonstrates operative steps and their reasons
downstream design ../../agents/skills/empirical-prompt-tuning.md evidence-based candidate revision and retention
downstream design ../../agents/skills/research-workflow.md selection data and final evaluation boundary
@dependency-end
-->

## Purpose

A procedure earns its place when it helps achieve the requested outcome or protects a guarantee at a real boundary. Put the decision in the guidance that owns it. Link to it from other entry points.

## Skill procedure derivation

[Revise a skill](../../agents/skills/empirical-prompt-tuning.md) using an observed task. If several instructions cause the same mistake, remove the repetition at its source. Compare the work and the result under the same request.

Keep decisions specific to one task with that task. Use the [implementation principles](../conventions/software-engineering-principles.md) and [artifact placement](../../agents/canonical/ARTIFACT_PLACEMENT.md) for shared decisions.
