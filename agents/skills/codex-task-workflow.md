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


## Purpose

Carry a selected repository change through implementation, verification, and
authorized delivery.

## Use When

Use after routing selects a repository change. Read-only advice keeps its scope.

## Execution route

Work from the target, agreed outcome, and governing contract. Reuse the existing
owner and tools. Use [Decision Order](agent-orchestration.md#decision-order) for
a missing decision and [cause localization](dependency-analysis.md#method) when
the failure owner is unclear.

Before editing code, read the applicable
[shared coding conventions](../../documents/conventions/README.md).
Open `../../documents/conventions/README.md` from this file's directory.
Apply the relevant guidance alongside the target repository's rules.

## Implementation and deletion

Before adding code or moving a responsibility, use
[code-decomposition](code-decomposition.md) to settle its placement and necessity.

Keep caller changes and retirement in the same change. Use
[change-review](change-review.md#procedure) to compare the final diff with the
placement decision and remove obsolete code, redundant helpers or branches,
unsupported stabilization, and unnecessary variables.

## Coordination handoff

When selected, use [subagent-bootstrap](subagent-bootstrap.md) for the handoff.

## Validation and delivery

Assess [completion readiness](../canonical/CODEX_COMPLETION.md#completion-readiness)
against the requested result. Verify an implementation at its normal entry
point or review the requested derivation itself. Use checks as evidence for
the completed work.

When a result fails or remains unverified, derive the required final state
from the original requirement and compare it with the observed result using
the [investigation guidance](../../ROOT_AGENTS.md#always-on-boundary).
Repair the owning cause or choose a supported mechanism, then verify the
original result at its normal entry point.

Follow [Task Entry](../../ROOT_AGENTS.md#task-entry) when resuming or completing
the task.
