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

編集前に、既存の仕組みで満たせる範囲と不足を示し、変更先と理由を説明します。既定値や規則は実際に判断する箇所で定義し、利用側はそこから読み取ります。共通の既定値や必須条件にする範囲は、同じ不具合が起こり得る利用先に限ります。個別の希望はその依頼に適用します。合意の変更は[判断の順序](../skills/agent-orchestration.md#decision-order)に従います。

## 5. Implementation

1. [責務と依存](../skills/code-decomposition.md)から置き場所を決め、既存経路を再利用します。
2. 利用側を同じ定義に揃え、必要な配布物を正本から再生成します。依存関係が変われば[依存宣言](../../documents/design/dependency-manifest-design.md)を更新します。
3. [不要になった依存まで整理](../skills/refactor-loop.md#移行と確認)し、[利用側から差分](../skills/change-review.md#procedure)を見直します。
4. [元の成果を確認](CODEX_COMPLETION.md#6-validation)し、テストの失敗は[入力・API・独立 oracle](../skills/test-design.md)を分けます。

### Return from a repair detour

前提修正後は元の対象・操作・成果へ戻ります。新しい失敗や未達があれば原因と方法を見直します。許可済みの独立作業は続け、明示の読込・実行・停止条件を守ります。
