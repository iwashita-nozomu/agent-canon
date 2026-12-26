# research-workflow
<!--
@dependency-start
contract skill
responsibility Owns research-driven change: external evidence, comparison design, claim scope, and the post-run decision loop.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/algorithm-implementation-boundary.md equation-to-code boundary policy
upstream design ../../documents/experiments/experiment-critical-review.md critical evidence review
upstream design ../../documents/design/responsibility-rationale.md evidence-based instruction revision and evaluation reuse
downstream design literature-survey.md source search and source packet owner
downstream design experiment-lifecycle.md single-run and rerun owner
downstream design ../internal-routines/experiment-change-loop.md experiment decisions
@dependency-end
-->

## Procedure

研究の問いと採否条件から、前提を[文献](literature-survey.md)・[数理](computational-optimization.md#method-choice)・[既存結果](experiment-review.md)に照らします。競合する説明を区別でき、判断が変わるときに[実験](experiment-lifecycle.md#method)を選びます。

結果が説明と食い違うときは前提に戻り、[既存結果の再解釈と手法の修正](../internal-routines/experiment-change-loop.md)を検討します。効果を切り分ける変更は分け、役目を終えた補正を除きます。結論の範囲は観測から識別できた効果に合わせます。

## Evidence Reading

ソース、条件、結果、判断を既存の記録でつなぎ、[報告書](report-writing.md)で結果・解釈・適用範囲を分けます。

### Selection and Final Evaluation

汎化を主張するなら選択・停止に使ったデータを明示し、版を固定して未使用データで評価します。再調整に使ったデータも選択に含め、同じケースの再検証は既知条件とします。
