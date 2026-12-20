# experiment-review
<!--
@dependency-start
contract skill
responsibility Documents experiment-review for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design experiment-lifecycle.md experiment lifecycle workflow
upstream design research-workflow.md research claim and comparison boundary
upstream design report-writing.md numerical and runtime result presentation order
upstream design ../../documents/experiments/experiment-critical-review.md critical evidence review
@dependency-end
-->

## Review Procedure

依頼全体と仕様から、何をどの時点で観測すれば結論が変わるかを確認します。
既存の実行結果と条件を調べ、採否が解釈に依存するときは質問します。
追加の測定が必要なら[実験の選択](experiment-lifecycle.md#method)に従います。

## Evidence Review

- 数式、実装、入力、停止条件の対応を確認します。比較では対象、分母、失敗例を揃え、
  ばらつきと実用上の差から主張を評価します。
- 図表の軸、単位、集計、欠測の扱いを元の結果と照合します。
  [数値結果と実行時の結果](report-writing.md#numerical-and-runtime-results)を分けます。
- 実装のレビューでは、実際の起動経路、設定の所有者、子プロセスの環境と
  保存先を追います。管理対象の実験では登録コマンドと `EXPERIMENT_RUN_DIR`、
  GPU 実行では[実行環境](gpu-execution.md)を確認します。
- コードの削除や数理的な誤りが判明したら、
  [結果の取り下げ](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)
  を適用し、集計、図表、主張への影響を確認します。
