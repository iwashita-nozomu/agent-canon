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

[依頼全体](agent-orchestration.md#decision-order)を把握し、対象の[規約](../../documents/conventions/README.md)に従います。原因が不明な不具合は[原因調査](dependency-analysis.md#method)から始めます。

## Implementation and deletion

[実装の正本](../canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)で既存の責務と変更先を照合し、[差分](change-review.md#procedure)を利用側から見直します。

## Validation and delivery

[検証と完了](../canonical/CODEX_COMPLETION.md#6-validation)で依頼の全成果を確認します。
