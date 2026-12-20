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

研究上の問いと対象全体を明らかにし、既存の結果と仮定からどこまで論証できるかを確認します。
[文献調査](literature-survey.md)で原典と適用範囲を確かめ、数値手法は
[手法の選択](computational-optimization.md#method-choice)に従って選びます。

判断に必要な観測が残る場合は、[実験](experiment-lifecycle.md#method)で
どの仮定を確かめるかを示します。既存結果は[実験レビュー](experiment-review.md)
で条件と主張を照合します。一緒に変えた要素の効果は、実験設計で区別できる範囲で述べます。

## Evidence Reading

再現に必要なソース、条件、実行結果と判断を既存の記録でつなぎます。
[報告書](report-writing.md)では結果、解釈、結論の適用範囲を区別します。

### Selection and Final Evaluation

未見条件への一般化を主張するときは、候補選択と停止判断に使ったデータを明示し、
選択した版を固定して未使用のデータで評価します。結果を見て再調整した場合は
そのデータも選択に含めます。同一ケースの再検証は既知条件の結果として扱います。
