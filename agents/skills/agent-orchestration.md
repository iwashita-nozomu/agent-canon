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

Start with what the user needs to decide or achieve across the request.
Trace how the named target contributes to that outcome. Check the first
explanation against the governing sources, similar cases and paths that
behave differently. Prioritize what changes the answer.

When several symptoms share a cause, address it once. Recheck the combined
result against the full request. Revisit assumptions when gaps remain.

Ask before changing agreed scope, results, guarantees or approach. Explain
the evidence and effect of the decision. Continue independent work.

## Owner-First Read Trace

Use the skill that owns the outcome. Consult the [task skill sets](README.md#task-skill-sets)
when ownership is unclear. Follow a specialist link for the question it resolves.

## Local Capability Priority

Use existing tools and running jobs in dependency order. On failure,
[trace the cause](dependency-analysis.md#method) and resume from the last useful result.

## Delegation selection

Delegate for an explicit request, independent judgment or separable work
that justifies the handoff. Use [subagent-bootstrap](subagent-bootstrap.md)
for execution and [communication](../COMMUNICATION_PROTOCOL.md) for handoffs.

Return evidence and decisions that affect scope or delivery to the parent.

## Review Activation And Adjudication

Use [change-review](change-review.md) to verify findings against reachable
behavior. Add specialists for distinct questions requiring their expertise.
