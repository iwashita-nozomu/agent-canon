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

利用側が求める結果を、入力から出力まで保つべき性質に分けます。原因が分かったら[設計の前提に戻り](../skills/agent-orchestration.md#decision-order)、既存の型・式・API の組み合わせでその性質が成り立つ構成を探します。変更先と、要求全体を満たせる理由を編集前に説明します。

同じ理由が成り立つ利用先で規則を共有し、既定値は実際に判断する箇所で定義します。個別の希望はその依頼に適用します。

## 5. Implementation

1. [責務と依存](../skills/code-decomposition.md)から置き場所を決め、既存経路を再利用します。
2. 利用側を同じ定義に揃え、必要な配布物を正本から再生成します。依存関係が変われば[依存宣言](../../documents/design/dependency-manifest-design.md)を更新します。
3. [不要になった依存まで整理](../skills/refactor-loop.md#移行と確認)し、[利用側から差分](../skills/change-review.md#procedure)を見直します。
4. [元の成果を確認](CODEX_COMPLETION.md#6-validation)し、テストの失敗は[入力・API・独立 oracle](../skills/test-design.md)を分けます。

### Return from a repair detour

作業中に前提が変わったら、その影響を受ける設計と実装を見直し、役目を終えた補正や状態を除きます。有効な成果を引き継ぎ、元の目的から残る作業を組み直します。
