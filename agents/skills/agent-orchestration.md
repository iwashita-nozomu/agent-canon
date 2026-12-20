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

Identify all requested outcomes, constraints and affected entry points.
Treat the first explanation as a hypothesis. Check it against other affected
paths and the governing sources before choosing a repair. Reopen the choice
when results disagree or leave part of the request unverified.

Ask before changing agreed scope, results, guarantees or approach. Explain
the evidence and effect of the decision. Continue independent work.

## Owner-First Read Trace

Use the registered Skill and resolve links from its directory. Read independent
sources together. For uncertain routing, check [route candidates](../../documents/tools/route.md)
against the full request. Use [computational-optimization](computational-optimization.md)
for model assumptions, losses and parameter choices.

## Skill and tool cooperation

Run the tool on the requested target and follow pending operations through
completion. On failure, [trace the cause](dependency-analysis.md#method)
and resume the original operation. Reuse successful evidence while the inputs,
revision, permissions and required effect still match.

## Local Capability Priority

Prefer the available [task skill set](README.md#task-skill-sets). Return tool
results to the responsible author. Run consumers after prerequisites and
parallelize independent work. Preserve successful results across retries.

## Delegation selection

Delegate for an explicit request, independent judgment or separable work
that justifies the handoff. Use [subagent-bootstrap](subagent-bootstrap.md)
for execution and [communication](../COMMUNICATION_PROTOCOL.md) for handoffs.

## Write-Capable Handoff Validation Trust Boundary

Use the agreed validation and required static checks. Reuse running jobs.
Return unexpected scope changes and blocked checks to the parent.

## Decision Sufficiency Packet

Resolve decision-changing gaps from available sources. Carry the rationale
in the conversation or existing handoff.

## Review Activation And Adjudication

Use [change-review](change-review.md) to verify findings against reachable
behavior. Add specialists for distinct questions requiring their expertise.

## Optional Spec Kit feature route

For a selected Spec Kit project, use its [Codex integration](https://github.github.io/spec-kit/integrations/codex.html)
and [adoption guide](https://github.github.io/spec-kit/how-to/existing-projects.html).
Protect existing files before initialization. Before writing, verify the
target from `SPECIFY_FEATURE_DIRECTORY` or `.specify/feature.json`. The override
takes precedence and can persist across branch switches. For parallel work,
`SPECIFY_FEATURE_NO_PERSIST=1` keeps the shared pointer intact.
Use the feature's spec, plan and tasks directly. Resolve contradictions in
the source and verify implementation against the requested behavior.
