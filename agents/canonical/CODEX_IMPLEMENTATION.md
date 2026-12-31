# Codex Implementation

<!--
@dependency-start
contract agent-runtime
responsibility Owns design admission, implementation scope, dependencies, and implementation execution.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
@dependency-end
-->

## Reader Map

Use the [implementation decisions](ROOT_IMPLEMENTATION.md) for design choices
and the [task workflow](../skills/codex-task-workflow.md) for delivery.

## Design Integrity Gate

[設計の前提](../skills/agent-orchestration.md#decision-order)に沿って、既存の型・式・API を活かせる部分と置き換える部分を決めます。

同じ理由が成り立つ利用先で規則を共有し、既定値は実際に判断する箇所で定義します。個別の希望はその依頼に適用します。

## 5. Implementation

[責務と依存](../skills/code-decomposition.md)に沿って[移行](../skills/refactor-loop.md#移行と確認)し、配布物と[依存宣言](../../documents/design/dependency-manifest-design.md)を実装に揃えます。

[差分](../skills/change-review.md#procedure)と[実際の結果](CODEX_COMPLETION.md#6-validation)を要求に照らします。テストが失敗したら[入力・API・独立した期待値](../skills/test-design.md)のどこに差があるかを確認します。

### Return from a repair detour

修正中に前提が変わったら、[残る課題に合う手順](../skills/task-routing.md#in-flight-skill-reads)を選び直します。
