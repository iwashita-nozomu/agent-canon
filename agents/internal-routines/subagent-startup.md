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
@dependency-end
-->

## Reader Map

選択済みサブエージェントの内部入口。公開スキル・登録表・`.codex/config.toml` の起動面ではありません。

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

選択した委譲は [$subagent-bootstrap](../skills/subagent-bootstrap.md) と [共通 handoff](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule) を使います。別の起動フィールド・capsule schema を作らず、親が選ばなかった委譲を役割側で許可しません。

## Guided Debugging Reader

The parent applies [user-guided debugging](../skills/user-guided-debugging.md#use-when)
when the user requests that cadence. It owns the work directly and does not
launch or reuse a child for that work. Normal delegation needs no read of this
Skill. If the cadence changes while a child is active, contact only the affected
child: stop its affected operations and return the evidence to the parent without
starting new work. Preserve actual writer state and unresolved results.
