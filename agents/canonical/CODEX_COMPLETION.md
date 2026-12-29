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

成果に応じて通常入口・完成品・導出を確認し、有効な検証結果を再利用します。AgentCanon CI は [既存の範囲](../internal-routines/static-check.md)。失敗や未確認の点は[原因](../skills/dependency-analysis.md#method)を踏まえて[残りの作業を組み直し](CODEX_IMPLEMENTATION.md#return-from-a-repair-detour)、依頼に必要な実行結果まで追跡します。

## Completion Readiness

委譲を含む統合結果を全成果と照合し、公開時は宛先で読み戻します。[結果・理由・根拠](ROOT_DELIVERY.md#result-reporting)を伝え、阻害された成果は試した方法・残る条件を示します。完了後は次の指示を待ちます。
