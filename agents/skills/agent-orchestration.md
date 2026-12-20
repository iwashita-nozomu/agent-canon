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

Identify requested outcomes, constraints and entry points. Treat the first explanation as a hypothesis; [trace competing causes](dependency-analysis.md#method) and reopen the choice if evidence disagrees or coverage is incomplete.

Ask before changing agreed scope, results, guarantees or approach. Explain the evidence and effect; continue independent work.

## Owner-First Read Trace

Resolve links from the installed Skill's directory. Use [task skill sets](README.md#task-skill-sets) if ambiguous and [numerical method selection](computational-optimization.md) for assumptions, losses and parameters.

## Skill and tool cooperation

Follow the requested operation through completion via [bounded diagnosis](../canonical/ROOT_EXECUTION.md#configured-execution-and-bounded-diagnosis). Reuse evidence only while inputs, revision, permissions and required effect match.

## Local Capability Priority

Use existing tools and running jobs. Run consumers after their prerequisites.

## Delegation selection

Delegate for explicit requests, independent judgment or separable work. Use [subagent startup](subagent-bootstrap.md) and [handoffs](../COMMUNICATION_PROTOCOL.md). Return evidence and decisions affecting scope or delivery.

## Review Activation And Adjudication

Use [change-review](change-review.md) for reachable effects; add specialists only for distinct questions.

## Optional Spec Kit feature route

For a selected Spec Kit project, use its [Codex integration](https://github.github.io/spec-kit/integrations/codex.html)
and [adoption guide](https://github.github.io/spec-kit/how-to/existing-projects.html).
Protect existing files before initialization. Before writing, verify the
target from `SPECIFY_FEATURE_DIRECTORY` or `.specify/feature.json`. The override
takes precedence and can persist across branch switches. For parallel work,
`SPECIFY_FEATURE_NO_PERSIST=1` keeps the shared pointer intact.
Use the feature's spec, plan and tasks directly. Resolve contradictions in
the source and verify implementation against the requested behavior.
