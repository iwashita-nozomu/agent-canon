# Agent coordination boundaries

<!--
@dependency-start
contract design
responsibility Defines the remaining role and tool-call owners after custom run-bundle retirement.
upstream design ../../agents/COMMUNICATION_PROTOCOL.md native collaboration
upstream design rust-agent-tool-migration.md retained tool migration
upstream design ../../templates/agents/design_brief.md design report template
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/routing.rs owns native task/role consistency
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/issue_sync.rs owns IssueSync resident receipt commands
@dependency-end
-->

## Decision

Codex owns collaboration; Git and the conversation carry scope, handoff and evidence. Retained tools do not recreate AgentTeam's retired task lifecycle, progress files, gates or close command.

## Remaining owners

Native role evaluation and runtime alignment read `agents/agents_config.json` and `agents/task_catalog.yaml`, not a Python facade. Math routing uses the task catalog and optimization Skill; design uses [existing brief](../../templates/agents/design_brief.md). `issue_sync.rs` stages receipts through existing bootstrap, Host owns native collaboration and closure. Hook/Eval data remain with archive owners; historical readers never create task files or active-run pointers. Retained tooling uses its Rust owner via native CLI; remove superseded implementation, exclusive support and obsolete callers together.
