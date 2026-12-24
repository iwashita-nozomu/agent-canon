<!--
@dependency-start
contract policy
responsibility Documents Python コメント for this repository.
upstream design ../common/03_comments.md common decision-comment policy
@dependency-end
-->

# Python コメント

この章は、Python 実装におけるコメント表記と、Python/JAX 固有の判断だけを補足します。
コメントが必要になる一般条件と変更時の同期は、共通コメント規約を正本とします。

## 要約

[共通コメント規約](../common/03_comments.md) を正本とし、Python 固有の例を補います。

## 規約

- 非自明な関数・メソッド・補助の直前に、判断・変換・状態遷移・境界を `# 責務:` で一行程度。
- `scan`、`while_loop`、`cond`、shape/dtype、安定化・許容差・丸めでは、コードから読めない前提、停止条件、分岐、失敗条件を局所に注記。
- 避けられない `cast`、`# type: ignore`、`pyright: ignore` は、runtime invariant と型設計だけで解消できない理由を直前に記載。
- 自明な property、stub、`Protocol`、`@overload`、dunder、小関数は対象外。説明する挙動が変われば同じ差分で同期します。
