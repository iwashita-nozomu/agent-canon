# report-writing
<!--
@dependency-start
contract skill
responsibility Writes evidence-backed reader-facing reports with semantic claim/evidence, inference, limitation, and action boundaries.
upstream design ../../documents/design/responsibility-rationale.md report semantics and finding-closure rationale
upstream design ../internal-routines/verification-result-structuring.md verification findings and completion reporting
upstream design change-review.md evidence-driven review and recheck
upstream design structure-planning.md pre-write outline and structural-decision owner
upstream design academic-writing.md conditional mathematical preliminary preparation
upstream design result-artifact-writeout.md raw result artifact placement skill
upstream design result-visualize.md reusable result visualization contract
upstream design code-visualization.md sole public visualization owner and typed projection contract
downstream implementation ../../.codex/personal/skills/report-writing/SKILL.md exposes this workflow as a runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Purpose

既存の検証結果や観測から、読者が判断に使える報告を作ります。

## Procedure

資料の仮定と判定基準を確認し、[報告の指針](../internal-routines/verification-result-structuring.md#structure-before-writeout)
に従って、結論と根拠、その適用範囲を示します。

1. 章立てを決めます。使える構成は再利用し、不足する構成は
   [structure-planning](structure-planning.md#before-prose) で決めます。
2. 伝える結果と配置を決めます。単発・低頻度で提示する結果は、
   [図表の選び方](result-visualize.md#chart-families) に従って本文で図・グラフを優先します。
3. 必要な図を再利用するか、[result-visualize](result-visualize.md) や
   [code-visualization](code-visualization.md) で作ります。
4. [long-form-writing](long-form-writing.md)、[paper-writing](paper-writing.md)、
   [academic-writing](academic-writing.md) から文書に合う執筆スキルで本文を書きます。

実験branchを報告する場合は起点・目的・差分を示します。数理の仮定の選択が残る場合は
[数理予備検討](academic-writing.md#mathematical-preliminary-preparation) を参照します。

数理・実験レポートでAIを使った場合は、利用箇所、検証、人が決めたことを記載します。
[AI Assistance](academic-writing.md#ai-assistance) を参照します。

## Numerical and runtime results

数理的に無効な実験結果が確認されたら、[実験結果の削除規約](../../documents/experiments/result-log-retention-and-visualization.md#remove-mathematically-invalid-experiment-results)
を使い、依存する図表や主張を報告から取り除きます。

数値結果が結論に必要な場合は、対象全体の数値結果を先にまとめ、その後に実行時・アーキテクチャの結果を示します。
同じrunやcaseを対応づけ、処理時間は観測値として示します。
必要な数値が未取得、または測定が失敗した場合は、同じ節で状態と理由を示します。

## Draft review

[レビューと再確認](change-review.md#review-and-recheck) を下書きに適用します。
読者が章立てと図表から主張をたどれるかを確かめ、元の観測・比較対象・仮定から
その結論を導けるかを別の視点で読みます。判断を変えうる矛盾や根拠の不足が見つかったら、
該当する資料、図表、章立てに戻って修正します。修正した結論に依存する節や要約も読み直します。

## Output

Markdownを既定とします。Google Docsでの納品は
[既存の連携手順](README.md#installed-external-skill-handoffs) を使います。

## Boundary

報告は結果と解釈を扱い、raw artifactの保存は [result-artifact-writeout](result-artifact-writeout.md) が担います。
