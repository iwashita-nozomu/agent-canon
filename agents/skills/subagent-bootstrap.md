# subagent-bootstrap

<!--
@dependency-start
contract skill
responsibility Launches selected child handoffs and durable coordination without duplicating role policy.
upstream design ../task_catalog.yaml workflow and role guidance
upstream design ../canonical/CODEX_SUBAGENTS.md role, authority, and lifecycle policy
upstream design ./agent-orchestration.md current-agent default and delegation selection
upstream design ../COMMUNICATION_PROTOCOL.md handoff and context boundary
upstream design ../internal-routines/subagent-startup.md selected private startup route
upstream design ./git-workflow.md prepared writer checkout
downstream design ../../.codex/personal/skills/subagent-bootstrap/SKILL.md runtime discovery adapter
@dependency-end
-->

## Launch and Handoff

Use [delegation selection](agent-orchestration.md#delegation-selection)
and the [configured roles](../canonical/CODEX_SUBAGENTS.md).
Pass the [assignment](../COMMUNICATION_PROTOCOL.md#handoff-packet) through
native collaboration. Identify the role, source, existing work and remaining
question. Keep publication, merge and release decisions with the parent.

### Luna

Honor the requested model and effort. Surface any availability problem before
switching models. Distinguish the request from the settings confirmed by the
child's runtime metadata.

## Reuse and Parallel Work

Continue with the same agent while its responsibility, context, authority
and validation still fit. Send the change since the last handoff.
Use a fresh agent for independent review or
incompatible assignments. Give concurrent writers separate checkouts and
disjoint paths. Serialize edits in a shared checkout.

## Subagent Return Investigation

Verify the returned work against the assignment. When a child is still active,
continue independent work and wait for completion. If it repeats an unchanged
attempt, pass the missing evidence or change the approach. Preserve its work
and settle write ownership before taking over.
