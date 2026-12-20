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

編集前に役割と要求を満たす理由を示し、公開入力・利用側・状態所有・失敗条件をたどります。バグは[原因](../skills/dependency-analysis.md#method)、新規処理は既存の仕組みと不足を確認します。成果・契約・基本方針を変える場合は [判断の順序](../skills/agent-orchestration.md#decision-order)、通常の実装判断は所有側で扱います。

## 5. Implementation

1. [責務と依存](../skills/code-decomposition.md)から置き場所を決め、既存経路を再利用します。
2. 所有側と利用側を揃え、生成物を更新し、意味が変われば[依存宣言](../../documents/design/dependency-manifest-design.md)を直します。
3. 旧実装・不要な引数・専用補助を退役させ、[差分](../skills/change-review.md#procedure)から冗長処理と利用側の退行を確認します。
4. [元の成果を確認](CODEX_COMPLETION.md#6-validation)し、テストの失敗は[入力・API・独立 oracle](../skills/test-design.md)を分けます。

### Return from a repair detour

前提修正後は元の対象・操作・成果へ戻ります。新しい失敗や未達があれば原因と方法を見直します。許可済みの独立作業は続け、明示の読込・実行・停止条件を守ります。
