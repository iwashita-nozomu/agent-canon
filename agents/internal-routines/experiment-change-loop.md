# experiment-change-loop
<!--
@dependency-start
contract agent-runtime
responsibility Documents experiment-change-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->

## Canonical Loop

差や欠落が見つかったら、研究の問いから必要な観測を導き、仮説・手法・実装・集計のどこで意味が変わったかをたどります。指標が改善しても、その改善が目的を支持するかを確認します。

集計の誤りなら、有効な保存結果から目的の量を求め直します。手法の前提が崩れたら[原理から解法を見直し](../skills/computational-optimization.md#method-choice)、旧方針に依存した補正や予定を外します。変更の影響を受けた結果は[保管規約](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)に従って扱います。

残る不確実性のうち、何が分かれば判断が変わるかを示し、[必要な測定](../skills/experiment-lifecycle.md#method)を選びます。効果を識別するために必要な条件を揃え、結論と根拠を既存報告に反映します。
