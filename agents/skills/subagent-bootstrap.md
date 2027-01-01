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

Choose [when to delegate](agent-orchestration.md#delegation-selection) and a [role](../canonical/CODEX_SUBAGENTS.md). Share the [assignment](../COMMUNICATION_PROTOCOL.md#handoff-packet) through native collaboration. The parent retains publication and integration decisions.

### Luna

Honor the requested model and effort. Surface any availability problem before
switching models. Distinguish the request from the settings confirmed by the
child's runtime metadata.

## Reuse and Parallel Work

Reuse the agent with the relevant context. For independent review use a fresh agent. Separate concurrent writers by checkout and path.

## Subagent Return Investigation

Check returned work against the request. If work stalls, share new evidence and settle write ownership before taking over.
