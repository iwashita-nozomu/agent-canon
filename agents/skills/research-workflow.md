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
downstream design adaptive-improvement-loop.md backlog-driven iteration owner
@dependency-end
-->

## Procedure

問い・対象・仮定を定め、[文献調査](literature-survey.md)と[手法の選択](computational-optimization.md#method-choice)で既知の範囲を確認します。判断を変える観測に限り[実験](experiment-lifecycle.md#method)を選びます。既存結果と比較条件は[実験レビュー](experiment-review.md)で照合し、同時変更の効果は識別できた範囲だけ述べます。

## Evidence Reading

ソース、条件、結果、判断を既存の記録でつなぎ、[報告書](report-writing.md)で結果・解釈・適用範囲を分けます。

### Selection and Final Evaluation

汎化を主張するなら選択・停止に使ったデータを明示し、版を固定して未使用データで評価します。再調整に使ったデータも選択に含め、同じケースの再検証は既知条件とします。
