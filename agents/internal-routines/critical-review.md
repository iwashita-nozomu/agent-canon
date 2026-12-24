# critical-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents critical-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

実験の比較条件、証拠不足、過大主張を確認します。

## Use When

実験の主張・ベンチマークの結論・比較の公正さを検討するとき。

## Core Reference

- [documents/experiments/experiment-critical-review.md](../../documents/experiments/experiment-critical-review.md)

## Expected Outcome

観測と解釈を分け、比較の不一致、根拠不足、過大主張から[必要な対応](#decision-hints)を示します。

## Mandatory Checklist

[実験のレビュー基準](../../documents/experiments/experiment-critical-review.md)を適用します。同じケース・条件（timeout、ハードウェア、dtype）で比較し、基準・先行手法、標本数、ばらつきを確認します。集計値だけでなく失敗・例外・不安定域・否定的結果も示します。

## Decision Hints

[既存の判断状態](experiment-change-loop.md#decision-states)を使います。証拠は足りるなら文章修正、比較や補助解析が足りないなら追加検証、実験条件が崩れていれば再実行。主張と根拠が釣り合えば承認です。

## Boundary

報告の構成は [report-review](report-review.md)、実装差分は [change-review](../skills/change-review.md)。
