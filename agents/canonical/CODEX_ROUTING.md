# Codex Routing

<!--
@dependency-start
contract agent-runtime
responsibility Owns task classification, skill and profile selection, and Codex-specific routing.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../task_catalog.yaml typed family and execution-route selection
@dependency-end
-->

## Runtime Profile And Risk Selection

成果、読書き権限、実行環境を確認します。製品は project の規定コマンド、AgentCanon は [実行境界](ROOT_EXECUTION.md)。

## Task Classification

[目的と影響](../skills/agent-orchestration.md#decision-order)から、助言・調査・許可された変更のどれが必要かを判断します。複数の成果に共通する作業は一度にまとめます。

## Contract-Required Skill Set

担当が明らかなら[そのスキル](skills.md#skill-paths)へ進みます。担当の選択には[目的別の一覧](../skills/README.md#task-skill-sets)、登録名や依存関係の調査には[経路の確認](../skills/task-routing.md)を使います。

## 2. Workflow Selection

Use [orchestration](../skills/agent-orchestration.md) to coordinate independent
work and [subagents](CODEX_SUBAGENTS.md) for delegated responsibilities.
Keep the full goal visible in each handoff.

## 3. Placement

Use [code decomposition](../skills/code-decomposition.md) for implementation
boundaries and [artifact placement](ARTIFACT_PLACEMENT.md) for generated work.
