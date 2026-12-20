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

```text
agents/internal-routines/subagent-startup.md
```

The historical labels `subagent-beginning`, `_subagent-beginning`, `subagent-startup`, `_subagent-startup` are not public names or aliases. Exclude them from `SKILLS`, `ACTIVE_SKILLS`, prompt routes, route CLI aliases, `.codex/config.toml` and the public catalog. Public hyphen-case names are catalog-backed and discovered via `.codex/personal/skills/<skill>/SKILL.md`.

## Handoff Use

選択した委譲は [$subagent-bootstrap](../skills/subagent-bootstrap.md) と [共通 handoff](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule) を使います。別の起動フィールド・capsule schema を作らず、親が選ばなかった委譲を役割側で許可しません。

## Guided Debugging Reader

When [user-guided debugging](../skills/user-guided-debugging.md#use-when) is requested, the parent executes directly without launching/reusing a child. Normal delegation skips this Skill. If cadence changes mid-run, contact only the affected child to stop its operations and return evidence, preserving writer state and unresolved results.
