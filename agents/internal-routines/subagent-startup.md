# Subagent Startup Internal Routine

<!--
@dependency-start
contract agent-runtime
responsibility Documents the canonical private subagent startup route and internal startup handoff routing.
upstream design README.md internal routine registry
upstream design ../COMMUNICATION_PROTOCOL.md owns Fresh Subagent Context Capsule fields
upstream design ../skills/dependency-analysis.md owns guided cadence activation and execution ownership
downstream design ../skills/subagent-bootstrap.md consumes the canonical private subagent startup route
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs strips private startup labels from prompt skill activation
@dependency-end
-->

## Handoff use

[分担](../skills/subagent-bootstrap.md)に必要な文脈を[既存の引き継ぎ](../COMMUNICATION_PROTOCOL.md#handoff-packet)で渡します。[利用者が一件ずつ案内する調査](../skills/dependency-analysis.md#guided-debugging)は親が担当します。
