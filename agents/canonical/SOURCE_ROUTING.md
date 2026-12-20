# AgentCanon Source Routing
<!--
@dependency-start
contract agent-runtime
responsibility Routes source readers to one responsibility-specific starting section when its decision is unresolved.
upstream design ../../documents/design/entrypoint-owner-map.md root entrypoint grammar and responsibility boundary
upstream design ../../AGENTS.md minimal always-loaded source entrypoint
downstream design CODEX_WORKFLOW.md conditional phase selection
downstream design ROOT_IMPLEMENTATION.md implementation decisions
downstream design ROOT_EXECUTION.md execution and checkout decisions
downstream design ROOT_DELIVERY.md writing and delivery decisions
@dependency-end
-->

## Repository Role

未解決な操作だけを引く任意の索引。担当が既知なら正本へ進みます。生成物は所有元の案内を維持します。

## Reader Map

| 未解決な判断 | 正本 |
| --- | --- |
| 会話・作業の区別／入力、作業段階 | [依頼の種類](../internal-routines/chatgpt-codex-routing.md)、[ワークフロー](CODEX_WORKFLOW.md#reader-map) |
| 役割とスキル／検出・実行の入口 | [選択手順](../skills/agent-orchestration.md#decision-order)、[スキルの配置](skills.md#skill-paths) |
| 契約と設計／証明・数値検証 | [実装判断](ROOT_IMPLEMENTATION.md#simplest-complete-implementation)、[意味上の義務](../../documents/design/semantic-responsibility-contract.md)、[設計との照合](../internal-routines/design-implementation-correspondence.md) |
| コマンド失敗／checkout・依存・保管・委譲 | [実行境界](ROOT_EXECUTION.md) |
| 構造変更／文書の配置 | [構造整理](../skills/structure-refactor.md)、[置き場所](ARTIFACT_PLACEMENT.md#この文書の読み方) |
| 証拠・完了／以前の実施結果 | [完了](CODEX_COMPLETION.md#reader-map)、[結果報告](ROOT_DELIVERY.md#result-reporting)、[既存記録](../../documents/operations/notes-lifecycle.md#retrieve-before-deciding) |
| AgentCanonの公開／GitHub書込 | [AgentCanon更新](../skills/agent-canon-update.md)、[PR処理](../skills/pr-processing.md#work-from-the-current-connected-session) |

## Always-On Boundary

共通制約は [ROOT_AGENTS.md](../../ROOT_AGENTS.md)。この索引は起動時の読み物でも実行チェックリストでもありません。

## Runtime Owner Map

実行入口は [bootstrap](CLI_ENTRYPOINTS.md#host-entrypoint)と[実行コマンド](CLI_ENTRYPOINTS.md#tool-commands)、workflow／role 候補と public Skill は [各登録表](../TASK_WORKFLOWS.md#workflow-contract-owners)。公開は [AgentCanon更新](../skills/agent-canon-update.md)、実装判断は [工学原則](../../documents/conventions/software-engineering-principles.md)。検証は公開時の Git 読み戻しと変更した表面に対応する既存経路を使います。

## Task Entry

依頼区分・担当・段階が不明なら該当の正本を読み、決定は前提が変わるまで再利用します。候補の役割・スキルは一覧にあるだけでは有効化しません。

## Validation Routing

Use [the CI entry points](../internal-routines/static-check.md) for AgentCanon.
