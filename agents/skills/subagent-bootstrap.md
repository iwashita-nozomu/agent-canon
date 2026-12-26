# subagent-bootstrap

<!--
@dependency-start
contract skill
responsibility Launches selected child handoffs and durable coordination without duplicating role policy.
upstream design ../task_catalog.yaml workflow and role guidance
upstream design ../canonical/CODEX_SUBAGENTS.md role, authority, and lifecycle policy
upstream design ./agent-orchestration.md current-agent default and delegation selection
upstream design ../COMMUNICATION_PROTOCOL.md handoff and context boundary
upstream design ./direct-luna-communication.md selected Luna runtime exchange
upstream design ../internal-routines/subagent-startup.md selected private startup route
upstream design ./repository-topic-clone.md prepared writer checkout
downstream design ../../.codex/personal/skills/subagent-bootstrap/SKILL.md runtime discovery adapter
@dependency-end
-->

## Launch and Handoff

Use [delegation selection](agent-orchestration.md#delegation-selection)
and the [configured roles](../canonical/CODEX_SUBAGENTS.md).
Pass the [assignment](../COMMUNICATION_PROTOCOL.md#handoff-packet) through
native collaboration. Include the checkout and allowed paths for writers.
For Luna, use [profile guidance](direct-luna-communication.md).

## Reuse and Parallel Work

Continue with the same agent while its responsibility, context, authority
and validation still fit. Use a fresh agent for independent review or
incompatible assignments. Give concurrent writers separate checkouts and
disjoint paths. Serialize edits in a shared checkout.

## Subagent Return Investigation

Verify the returned work against the assignment. When a child is still active,
continue independent work and wait for completion. If it repeats an unchanged
attempt, pass the missing evidence or change the approach. Preserve its work
and settle write ownership before taking over.
