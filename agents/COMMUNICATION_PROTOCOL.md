# Agent Communication Protocol
<!--
@dependency-start
contract agent-runtime
responsibility Documents Agent Communication Protocol for this repository.
upstream design ../README.md repository entrypoints
upstream design ../documents/design/request-intent-and-update-relation.md compact active-context and handoff projection
downstream design skills/agent-orchestration.md routes pre-edit investigation before path selection
downstream design skills/codex-task-workflow.md consumes pre-edit investigation and context capsules
downstream design skills/subagent-bootstrap.md consumes fresh subagent context capsules
downstream design TASK_WORKFLOWS.md routes active design packet ownership
downstream design skills/codex-task-workflow.md consumes the active design packet contract
@dependency-end
-->


## Native Collaboration

Use [configured roles](canonical/CODEX_SUBAGENTS.md) and the host's native
collaboration tools. Keep decisions in the conversation or the existing
project record. The user authorizes scope. The parent coordinates ownership,
integration, verification and publication.

## Pre-Edit Repository Investigation

Apply [task intake](canonical/CODEX_INTAKE.md#1-intake) before dividing work.
Trace dependencies and competing explanations across the requested outcomes.
Share the current evidence, including assumptions that could change the
boundary. Use [design integrity](canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)
when a decision changes the implementation.

## Handoff Packet

Give the recipient the desired result, relevant source and assumptions,
allowed actions, protected paths, expected evidence and any explicit limits.
For writers, include the checkout and assigned paths. Preserve read-only roles.
Use [Luna settings](skills/direct-luna-communication.md) for Luna-specific fields.
Keep private data in its authorized environment.

### Checkout Identity Readback

Use the assigned checkout identity (directory, Git root, branch or detached
head, commit and repository). Refresh it after a checkout change or when
an operation depends on current state. Follow the [branch rules](../documents/operations/BRANCH_SCOPE.md)
for integration, publication and cleanup.

### Fresh Subagent Context Capsule

Include the full goal and the child's contribution, current decisions,
necessary contract excerpts, completed work, open dependencies and evidence
locations. On resumption, reconcile changes against the original request.
Preserve the user's latest corrections and compatible earlier requirements.

## Review Decision Boundary

Apply [review and recheck](skills/change-review.md#review-and-recheck).
Return evidence for each material finding and identify affected guarantees.
The implementer resolves accepted findings. The parent checks the result
against the complete request, including cross-component effects.
