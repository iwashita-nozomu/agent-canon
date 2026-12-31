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

利用側が必要とする保証と、現在の実装が選んだ手段を分けます。[設計の前提に戻り](../skills/agent-orchestration.md#decision-order)、目的から導いた構成に既存の型・式・API をどう活かせるかを考えます。現状を保つ場合の不具合や維持費も含めて判断し、変更先と理由を編集前に説明します。

同じ理由が成り立つ利用先で規則を共有し、既定値は実際に判断する箇所で定義します。個別の希望はその依頼に適用します。

## 5. Implementation

[責務と依存](../skills/code-decomposition.md)に沿って、共通の原因を解消する範囲を一緒に直します。構造そのものが原因なら置き換え、利用側の移行と[旧経路の撤去](../skills/refactor-loop.md#移行と確認)まで行います。必要な配布物と[依存宣言](../../documents/design/dependency-manifest-design.md)を実装に揃えます。

[差分](../skills/change-review.md#procedure)と[実際の結果](CODEX_COMPLETION.md#6-validation)を要求に照らします。テストが失敗したら[入力・API・独立した期待値](../skills/test-design.md)のどこに差があるかを確認します。

### Return from a repair detour

新しい事実が影響する設計と実装を見直し、役目を終えた補正や状態を除きます。[残る課題に合う手順](../skills/task-routing.md#in-flight-skill-reads)で目的の達成まで進めます。
