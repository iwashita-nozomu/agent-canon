# エージェント運用の入口
<!--
@dependency-start
contract reference
responsibility Documents エージェント運用の入口 for this repository.
upstream design README.md durable document index
upstream design ../../ROOT_AGENTS.md template-root Codex runtime instruction surface
upstream design ../../AGENTS.md standalone AgentCanon Codex runtime instruction surface
@dependency-end
-->


この文書は repo 運用から見た agent 運用の薄い入口です。

## この文書の読み方

旧参照の入口です。実装手順や runtime policy はリンク先が所有します。

## Codex Loading Priority

[Codex の指示読込順](https://developers.openai.com/codex/guides/agents-md/) に従います。
親は共通の [ROOT_AGENTS.md](../../ROOT_AGENTS.md) を明示的に取り込んだ通常の tracked
`AGENTS.md` を所有します。AgentCanon source の [AGENTS.md](../../AGENTS.md) は別の
入口であり、親へ直接コピーしたり runtime 投影を追加したりしません。
Skill、hook、rules、MCP、plugin は指示ファイルの読込順とは別です。

## Runtime Instruction Surfaces

The executable policy projection is owned by the canonical runtime instructions,
role configuration, collaboration protocol, and selected operation owners. This
adapter only links to those surfaces; it does not duplicate their policy.

- [ROOT_AGENTS.md](../../ROOT_AGENTS.md)
- [AGENTS.md](../../AGENTS.md)
- [.github/AGENTS.md](../../.github/AGENTS.md)
- [.codex/README.md](../../.codex/README.md)

## Workflow And Skill Canon

- [agents/agents_config.json](../../agents/agents_config.json)
- [agents/TASK_WORKFLOWS.md](../../agents/TASK_WORKFLOWS.md)
- [agents/COMMUNICATION_PROTOCOL.md](../../agents/COMMUNICATION_PROTOCOL.md)
- [agents/canonical/ARTIFACT_PLACEMENT.md](../../agents/canonical/ARTIFACT_PLACEMENT.md)
- [agents/canonical/CLI_ENTRYPOINTS.md](../../agents/canonical/CLI_ENTRYPOINTS.md)
- [agents/canonical/CODEX_WORKFLOW.md](../../agents/canonical/CODEX_WORKFLOW.md)
- [agents/canonical/CODEX_SUBAGENTS.md](../../agents/canonical/CODEX_SUBAGENTS.md)
- [agents/skills/README.md](../../agents/skills/README.md)
- [agents/skills/catalog.yaml](../../agents/skills/catalog.yaml)

## Skills

- Canonical path: `.codex/personal/skills/`

## 実行入口

作業・委譲は現在の Codex session で行います。ネイティブツールと各 role の順路は
[CLI entrypoints](../../agents/canonical/CLI_ENTRYPOINTS.md) と
[workflow](../../agents/TASK_WORKFLOWS.md) が所有します。

## repo 側の運用ルール

write authority は role 定義と現在の担当割当、handoff と review は
[Communication protocol](../../agents/COMMUNICATION_PROTOCOL.md) に従います。
実装判断は関連する設計・既存資料に基づき、review feedback は直前の execution role が反映してから引き継ぎます。
学術レビューでは文書構成・記号定義・論理・完全性を別 role とし、論文 draft では引用根拠も分けます。
