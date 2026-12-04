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

Codex provides agent execution and collaboration. Git and the current conversation
carry the agreed scope, handoff, progress, and completion evidence. The custom
AgentTeam facade, run bootstrap, per-task contract/progress files, stage gates,
and task-close command are retired. Retained tools do not recreate this workflow.

## Remaining owners

- `agents/agents_config.json` and `agents/task_catalog.yaml` remain the role and
  task configuration sources. Native `codex_agent_role_eval` and runtime
  alignment read them directly; the Python `team_config.py` facade is retired.
- Mathematical correction routing follows the task catalog and the
  computational-optimization skill. Design reports use the existing
  [design brief template](../../templates/agents/design_brief.md).
- `issue_sync.rs` builds the existing bootstrap commands for resident receipt
  staging. The host owns native collaboration and agent closure.
- Hook event publication and Eval accumulation retain their existing runtime
  and archive owners. Historical report readers may read existing artifacts;
  they do not require new task files or create active-run pointers.

Retained AgentCanon tool implementations move to their existing Rust owners.
Shell invokes the native CLI. Remove replaced implementations and exclusive
support code together with their obsolete callers.
