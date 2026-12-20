# codex-task-workflow

<!--
@dependency-start
contract skill
responsibility Carries a selected repository-changing task through its current owners and closeout.
upstream design ../canonical/CODEX_WORKFLOW.md phase selection
upstream design ../canonical/CODEX_IMPLEMENTATION.md design and implementation ownership
upstream design ../canonical/CODEX_COMPLETION.md validation and delivery
upstream design ../COMMUNICATION_PROTOCOL.md handoff boundary
upstream design ../task_catalog.yaml workflow and execution route
downstream design ../../.codex/personal/skills/codex-task-workflow/SKILL.md runtime discovery adapter
@dependency-end
-->

## Execution route

Use [Decision Order](agent-orchestration.md#decision-order) to establish
the full task. Trace the current behavior and [its cause](dependency-analysis.md#method)
through affected callers. Locate relevant [conventions](../../documents/conventions/README.md).

## Implementation and deletion

Before adding code, explain its role and placement using
[code-decomposition](code-decomposition.md). Apply the
[implementation sequence](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)
to the owner, consumers and obsolete paths together.
[Review the diff](change-review.md#procedure) for redundant branches, unused
variables and unsupported stabilization.

## Validation and delivery

Verify the requested behavior at its normal entry point or check the derivation.
If evidence conflicts or falls short, revisit the assumptions, repair the
cause and repeat the affected checks. Apply [completion readiness](../canonical/CODEX_COMPLETION.md#completion-readiness)
to every requested outcome.
