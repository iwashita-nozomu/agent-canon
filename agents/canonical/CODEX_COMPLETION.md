# Codex Completion

<!--
@dependency-start
contract agent-runtime
responsibility Owns completion evidence, validation, and delegation to the selected closeout owner.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../task_catalog.yaml bounded and coordination execution routes
upstream design ../skills/change-review.md evidence-driven review and recheck
@dependency-end
-->

## Reader Map

Use [delivery guidance](ROOT_DELIVERY.md) for the operation the user requested.

## 6. Validation

依頼の達成を判断できる根拠を選びます。必要な成果が得られないときは[原因](../skills/dependency-analysis.md#method)を調べ、[方法を見直します](CODEX_IMPLEMENTATION.md#return-from-a-repair-detour)。AgentCanon の CI は[既存の範囲](../internal-routines/static-check.md)です。

## Completion Readiness

委譲を含む統合結果を全成果と照合し、公開時は宛先で読み戻します。[報告](ROOT_DELIVERY.md#result-reporting)には、作業が残る場合に試した方法と残る条件を添えます。完了後は次の指示を待ちます。
