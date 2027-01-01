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

研究の問いと実際の測定が対応するかを見て、結果から言えることを示します。解釈が分かれるときは[その違いを決める根拠](../internal-routines/experiment-change-loop.md)をたどります。

## Evidence Review

[数値と実行時の結果](report-writing.md#numerical-and-runtime-results)を区別します。実行環境が差を生む場合は[実行経路](environment-maintenance.md#gpu)を追います。無効な結果とそれに依存する主張は[取り下げます](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)。
