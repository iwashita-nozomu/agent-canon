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

依頼が求める答えと資料の仮定を確かめ、[結論の組み立て](../internal-routines/verification-result-structuring.md#structure-before-writeout)
に従って、判断を決める観測とその理由を整理します。

1. 使える構成を再利用します。必要な章立てがないか、分割・統合・順序などが未決の場合だけ、
   [structure-planning](structure-planning.md#before-prose) で決めます。
2. 結果の理解に図表が役立つ場合は、[図表の選び方](result-visualize.md#chart-families) に従い、
   必要な図だけを再利用または作成します。図表を使わない報告では可視化 Skill を起動しません。
   図を作る場合は [result-visualize](result-visualize.md) を、コードや構造の図が必要な場合は
   [code-visualization](code-visualization.md) を選びます。
3. [long-form-writing](long-form-writing.md)、[paper-writing](paper-writing.md)、
   [academic-writing](academic-writing.md) から文書に合う執筆スキルを一つ選び、本文を書きます。

実験branchを報告する場合は起点・目的・差分を示します。数理の仮定の選択が残る場合は
[数理予備検討](academic-writing.md#mathematical-preliminary-preparation) を参照します。

数理・実験レポートでAIを使った場合は、利用箇所、検証、人が決めたことを記載します。
[AI Assistance](academic-writing.md#ai-assistance) を参照します。

## Numerical and runtime results

実験コードの削除や数理的な誤りで結果が取り下げられたら、[実験結果の削除規約](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)
を使い、依存する図表や主張を報告から取り除きます。

数値結果が結論に必要な場合は、対象全体の数値結果を先にまとめ、その後に実行時・アーキテクチャの結果を示します。
同じrunやcaseを対応づけ、処理時間は観測値として示します。
必要な数値が未取得、または測定が失敗した場合は、同じ節で状態と理由を示します。

## Draft review

[レビューと再確認](change-review.md#review-and-recheck) を下書きに適用します。
結論と要約が依頼の問いに答え、元の資料や導出が支える判断と一致するかを
確かめます。判断を変えうる矛盾や根拠の不足が見つかったら、
該当する資料、図表、章立てに戻って修正します。修正した結論に依存する節や要約も読み直します。

## Output

Markdownを既定とします。Google Docsでの納品は
[既存の連携手順](README.md#installed-external-skill-handoffs) を使います。
Notionでの納品は[Notionへのまとめ方](../../plugins/notion-summary/skills/notion-summary/SKILL.md)に従います。

## Boundary

報告は結果と解釈を扱い、raw artifactの保存は [result-artifact-writeout](result-artifact-writeout.md) が担います。
