# agent-orchestration

<!--
@dependency-start
contract skill
responsibility Selects workflow, Skill, role, and execution routes for repository work.
upstream design ../canonical/CODEX_ROUTING.md task and workflow selection
upstream design ../task_catalog.yaml typed workflow and execution route
upstream design ./catalog.yaml public Skill identity and discovery
upstream design ./skill-dependencies.yaml Skill prerequisites and ordering
upstream design ../COMMUNICATION_PROTOCOL.md collaboration capability and handoff boundary
upstream design ../../references/skill-tool-coordination.md existing and external capability assessment
upstream design README.md task skill composition and external Skill installation route
downstream design ../canonical/CODEX_INTAKE.md owner-first read route
downstream design ../canonical/CODEX_COMPLETION.md validation and closeout
downstream design ./codex-task-workflow.md repository execution
downstream design ./pr-processing.md dependent PR queues
@dependency-end
-->

## Decision Order

Separate the requested outcome and agreed constraints from assumptions
of the current approach. Use the governing sources, actual use and
counterexamples to locate the issue in the method, implementation or evaluation.

Act within scope. Explain how a change of plan affects the result. Ask
before changing agreed scope, results, guarantees or approach and continue
independent work.

## Owner-First Read Trace

Choose the skill for the decision at hand. Use the [task skill sets](README.md#task-skill-sets)
when ownership is unclear. [Change skills](task-routing.md#in-flight-skill-reads)
as the work reveals new questions.

## Local Capability Priority

Reuse existing tools and running jobs. On failure, [trace the cause](dependency-analysis.md#method)
and choose the next action that advances the requested result.

## Delegation selection

Delegate for an explicit request, independent judgment or separable work
that justifies the handoff. Use [subagent-bootstrap](subagent-bootstrap.md)
for execution and [communication](../COMMUNICATION_PROTOCOL.md) for handoffs.

Return evidence and decisions that affect scope or delivery to the parent.

## Review Activation And Adjudication

Use [change-review](change-review.md) to verify findings against reachable
behavior. Add specialists for distinct questions requiring their expertise.
