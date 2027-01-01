# エージェント運用の入口

<!--
@dependency-start
contract reference
responsibility Routes readers to canonical Codex and agent workflow owners.
upstream design README.md durable document index
upstream design ../../ROOT_AGENTS.md template-root Codex runtime instruction surface
upstream design ../../AGENTS.md standalone AgentCanon Codex runtime instruction surface
@dependency-end
-->

この文書は Codex agent 運用の入口です。各 runtime policy と実施手順はリンク先が所有します。

## この文書の読み方

指示読込と session 運用は分けて考えます。適用する正本を選び、そこにある契約を使います。

## Codex Loading Priority

[Codex の指示読込順](https://developers.openai.com/codex/guides/agents-md/)に従います。
Template project は [ROOT_AGENTS.md](../../ROOT_AGENTS.md) と tracked `AGENTS.md` を使います。
AgentCanon source の [AGENTS.md](../../AGENTS.md) は source 専用で、parent にコピーしません。

## Runtime Instruction Surfaces

- [ROOT_AGENTS.md](../../ROOT_AGENTS.md)
- [AGENTS.md](../../AGENTS.md)
- [.github/AGENTS.md](../../.github/AGENTS.md)
- [.codex/README.md](../../.codex/README.md)

Skills、hooks、rules、MCP、plugins は instruction file の読込順とは別の surface です。

## Workflow And Skill Canon

- Role: [.codex/config.toml](../../.codex/config.toml)
- Task and handoff: [TASK_WORKFLOWS.md](../../agents/TASK_WORKFLOWS.md), [COMMUNICATION_PROTOCOL.md](../../agents/COMMUNICATION_PROTOCOL.md)
- Workflow and command routes: [CODEX_WORKFLOW.md](../../agents/canonical/CODEX_WORKFLOW.md), [CLI_ENTRYPOINTS.md](../../agents/canonical/CLI_ENTRYPOINTS.md)
- Artifact ownership: [ARTIFACT_PLACEMENT.md](../../agents/canonical/ARTIFACT_PLACEMENT.md)
- Role guidance: [CODEX_SUBAGENTS.md](../../agents/canonical/CODEX_SUBAGENTS.md)
- Skill registry: [skills README](../../agents/skills/README.md), [catalog](../../agents/skills/catalog.yaml)

## Skills

Canonical installed skills use `.codex/personal/skills/`. Path and discovery rules are in
[Skill Paths](../../agents/canonical/skills.md#skill-paths).

## 実行入口

作業と委譲は現在の Codex session で行います。Native tools と role の route は
[CLI entrypoints](../../agents/canonical/CLI_ENTRYPOINTS.md) と
[task workflow](../../agents/TASK_WORKFLOWS.md) に従います。

## repo 側の運用ルール

Write authority、handoff、review は [Communication protocol](../../agents/COMMUNICATION_PROTOCOL.md) が所有します。
実装判断は対象の design と domain owner に従います。
