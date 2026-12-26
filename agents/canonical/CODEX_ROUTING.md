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

概念的助言・調査・許可された変更を区別し、依頼全体を [task family](../task_catalog.yaml) に照らします。対象が広がる、説明できない成果が残る場合は経路を見直します。

## Contract-Required Skill Set

担当が明らかな場合はそのまま進めます。候補が重なる場合は [task routing](../skills/task-routing.md) と [既存の正本](skills.md#skill-paths) を使い、必要になった専門家だけを追加します。

## 2. Workflow Selection

Use [orchestration](../skills/agent-orchestration.md) to coordinate independent
work and [subagents](CODEX_SUBAGENTS.md) for delegated responsibilities.
Keep the full goal visible in each handoff.

## 3. Placement

Use [code decomposition](../skills/code-decomposition.md) for implementation
boundaries and [artifact placement](ARTIFACT_PLACEMENT.md) for generated work.
