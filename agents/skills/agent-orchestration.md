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

Fix outcome, limits and entrypoint. [Test competing causes](dependency-analysis.md#method); reopen decisions on conflicting or incomplete evidence. Before changing agreed scope, outcome, guarantees or method, explain why and ask; continue unaffected work.

## Owner-First Read Trace

Resolve relative to the installed Skill. Use [skill sets](README.md#task-skill-sets) only if unclear; [numerical methods](computational-optimization.md) own assumptions, losses and parameters.

## Skill and tool cooperation

Complete the operation via [bounded diagnosis](../canonical/ROOT_EXECUTION.md#configured-execution-and-bounded-diagnosis). Reuse evidence only for matching inputs, revision, permissions and effect.

## Local Capability Priority

Use existing tools and running jobs. Run consumers after their prerequisites.

## Delegation selection

Delegate for explicit requests, independent judgment or separable work. Use [subagent startup](subagent-bootstrap.md) and [handoffs](../COMMUNICATION_PROTOCOL.md). Return evidence and decisions affecting scope or delivery.


## Review Activation And Adjudication

Use [change-review](change-review.md) for reachable effects; add specialists only for distinct questions.

## Optional Spec Kit feature route

For a selected Spec Kit project, use its [Codex integration](https://github.github.io/spec-kit/integrations/codex.html)
and [adoption guide](https://github.github.io/spec-kit/how-to/existing-projects.html).
Before writing, verify `SPECIFY_FEATURE_DIRECTORY` (takes priority across branches) or `.specify/feature.json`; parallel work uses `SPECIFY_FEATURE_NO_PERSIST=1`. Use its spec, plan and tasks directly; correct source contradictions and verify requested behavior.
