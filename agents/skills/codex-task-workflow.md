# codex-task-workflow

<!--
@dependency-start
contract skill
responsibility Carries a selected repository-changing task through its current owners and closeout.
upstream design ../canonical/CODEX_WORKFLOW.md phase selection
upstream design ../canonical/CODEX_IMPLEMENTATION.md design and implementation ownership
upstream design ../canonical/CODEX_COMPLETION.md validation and delivery
upstream design ../COMMUNICATION_PROTOCOL.md handoff boundary
upstream design ../task_catalog.yaml workflow and execution route
downstream design ../../.codex/personal/skills/codex-task-workflow/SKILL.md runtime discovery adapter
@dependency-end
-->

## Execution route

[依頼全体](agent-orchestration.md#decision-order)に関わる実装、設定、文書、配布先を共通の原因と依存関係でまとめます。原因が曖昧な箇所は[実際の挙動](dependency-analysis.md#method)をたどります。

## Implementation and deletion

[必要な性質から設計を選び](../canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)、[共通規約](../../documents/conventions/README.md)と対象言語の規約（[C++](../../documents/conventions/coding-conventions-cpp.md) など）に従います。途中で得た根拠に応じて[方針と作業を更新](../canonical/CODEX_IMPLEMENTATION.md#return-from-a-repair-detour)し、[差分](change-review.md#procedure)を利用側から見直します。

### MVP

試作では、既存の部品で依頼された操作を入口から結果までつなぎます。フロントエンドは指定された初期画面、または操作できる画面から始め、[ブラウザー](html-output.md)で確認します。利用者が試せるコマンド、URL、ファイルを示します。

## Validation and delivery

[検証と完了](../canonical/CODEX_COMPLETION.md#6-validation)では、変更した部分を組み合わせた結果を依頼の全成果と照合します。
