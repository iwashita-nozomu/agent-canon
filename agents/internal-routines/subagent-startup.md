# Subagent Startup Internal Routine

<!--
@dependency-start
contract agent-runtime
responsibility Documents the canonical private subagent startup route and internal startup handoff routing.
upstream design README.md internal routine registry
upstream design ../COMMUNICATION_PROTOCOL.md owns Fresh Subagent Context Capsule fields
upstream design ../skills/user-guided-debugging.md owns guided cadence activation and execution ownership
downstream design ../skills/subagent-bootstrap.md consumes the canonical private subagent startup route
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs strips private startup labels from prompt skill activation
downstream implementation ../../tests/agent_tools/test_route.py checks historical startup labels are not public aliases
@dependency-end
-->

## Reader Map

- Purpose: defines the private startup route used inside subagent handoff
  packets and generated run artifacts.
- Use When: a parent, stage owner, or `$subagent-bootstrap` prepares a fresh
  or reused subagent handoff and needs to name the internal startup owner
  without creating a public skill.
- Section path: Contract defines route identity and non-goals; Handoff Use
  explains what to carry into generated artifacts and prompts; Guided Debugging
  Reader defines the child read required at launch or reuse.
- Boundary: this file is an internal routine. It is not a public Codex skill,
  not a catalog entry, and not a `.codex/config.toml` activation surface.

## Contract

The canonical internal startup route is:

```text
agents/internal-routines/subagent-startup.md
```

Historical startup labels such as `subagent-beginning`,
`_subagent-beginning`, `subagent-startup`, and `_subagent-startup` are not
public skills, are not accepted route aliases, and must not be added to
prompt-routing lists. The leading underscore marks old private/internal label
text, not a public skill namespace.

Public skills remain plain hyphen-case, catalog-backed, and discoverable through
`agents/skills/catalog.yaml` plus `.codex/personal/skills/<skill>/SKILL.md`. Do not add
these historical startup labels to public `SKILLS`, `ACTIVE_SKILLS`,
`agents/skills/catalog.yaml`, `.codex/config.toml`, `agent-canon route --name` aliases,
or public prompt-routing skill lists.

## Handoff Use

`$subagent-bootstrap` cites this routine when preparing startup handoffs. The
schema for the handoff stays in [agents/COMMUNICATION_PROTOCOL.md](../COMMUNICATION_PROTOCOL.md); this
routine owns the internal startup route and its child reader instructions.

When delegation is selected, use the configured native Codex collaboration
route and the packet contract in
[COMMUNICATION_PROTOCOL](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule).
Keep route-specific context in that existing handoff; do not create a separate
run startup field or another capsule schema. Role instructions do not authorize
delegation that the parent task did not select.

## Guided Debugging Reader

At every orchestrated child launch or reuse, the parent includes the latest
user cadence instruction and these canonical `user-guided-debugging` sections
in the existing capsule's selected canon context:
[Use When](../skills/user-guided-debugging.md#use-when),
[Execution Ownership](../skills/user-guided-debugging.md#execution-ownership), and
[Boundary](../skills/user-guided-debugging.md#boundary). The child reads them
before its first delegated action, reusing unchanged reads. This applies with
using native collaboration; handoff fields remain protocol-owned.

Apply the Skill's activation condition to the latest user instruction. When
guided cadence is active, return the assignment and existing evidence to the
parent under Execution Ownership. Otherwise, continue the selected workflow
and its validation authority. Read further sections only at their own trigger.
