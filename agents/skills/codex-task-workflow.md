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

[要求全体の確定](agent-orchestration.md#decision-order)、[利用側までの原因調査](dependency-analysis.md#method)、関連[規約](../../documents/conventions/README.md)から始めます。

## Implementation and deletion

[実装の正本](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)で所有側・利用側・旧経路を揃えます。[役割と配置](code-decomposition.md)を説明し、[差分](change-review.md#procedure)で余分な分岐・変数・安定化を確認します。

## Validation and delivery

[検証と完了](../canonical/CODEX_COMPLETION.md#6-validation)を依頼の全成果に適用します。根拠が足りない場合は原因と前提を見直し、影響する確認をやり直します。
