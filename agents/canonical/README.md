# Agent Canonical Layout
<!--
@dependency-start
contract agent-runtime
responsibility Documents Agent Canonical Layout for this repository.
upstream design ../README.md agent canon overview
@dependency-end
-->


AgentCanon の共通手順・判断の正本です。通常は [AGENTS.md](../../AGENTS.md) と
登録済みの [スキル入口](skills.md#skill-paths) から、その作業に必要な節だけ開きます。

## 現在の構成

| 探すもの | 正本 |
| --- | --- |
| 作業の手順・担当 | [Codex Workflow](CODEX_WORKFLOW.md)、[Codex Subagents](CODEX_SUBAGENTS.md) |
| 調査・実装・実行・公開の共通判断 | [Implementation](ROOT_IMPLEMENTATION.md)、[Execution](ROOT_EXECUTION.md)、[Delivery](ROOT_DELIVERY.md) |
| 引継ぎ、次の担当、未解決の判断 | [Communication Protocol](../COMMUNICATION_PROTOCOL.md) |
| 置き場・入口・未解決の担当 | [Artifact Placement](ARTIFACT_PLACEMENT.md)、[CLI Entrypoints](CLI_ENTRYPOINTS.md)、[Source Routing](SOURCE_ROUTING.md) |
| スキルの一覧と配布 | [Skill Canon](skills.md)、[Skills](../skills/README.md) |

## 保守ルール

本文は `agents/` の担当箇所で直し、実行時の入口は短く保ちます。
