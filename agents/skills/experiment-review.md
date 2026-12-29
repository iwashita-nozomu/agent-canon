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

研究の問いと実際に測った量を照合し、既存結果が支持する結論と残る不確実性を示します。[手法や実験の見直し](../internal-routines/experiment-change-loop.md)で採否を左右する解釈が分かれる場合は利用者に確認します。

## Evidence Review

- 数式・実装・入力・停止条件を照合し、対象・分母・失敗例・ばらつきと実用差を確認します。
- 図表の軸・単位・集計・欠測を原結果と照合し、[数値と実行時の結果](report-writing.md#numerical-and-runtime-results)を分けます。
- 実際の起動経路、設定の所有者、子プロセスの環境・保存先を追い、管理実験では登録コマンドと `EXPERIMENT_RUN_DIR`、GPUでは[実行環境](environment-maintenance.md#gpu)を確認します。
- コード削除・数理の誤りでは[結果の取り下げ](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)を適用し、集計・図表・主張を見直します。
