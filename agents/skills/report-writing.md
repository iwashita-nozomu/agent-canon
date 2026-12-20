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

## Procedure

依頼全体に対する答えと[判断の根拠](../internal-routines/verification-result-structuring.md#structure-before-writeout)
を整理します。[構成](structure-planning.md#before-prose)を決め、必要な
[結果の図](result-visualize.md#chart-families)や[構造図](code-visualization.md)
を選んで作成し、[本文](long-form-writing.md)を書きます。

実験報告はブランチの起点・目的・差分を明示します。数理の仮定は
[予備検討](academic-writing.md#mathematical-preliminary-preparation)、
AIの利用実績は[AI Assistance](academic-writing.md#ai-assistance)を参照します。

## Numerical and runtime results

対象全体の数値結果を先にまとめ、次に同じ実行に対応する処理時間と
アーキテクチャの結果を示します。測定に問題があれば該当箇所で理由を述べます。
[取り下げた実験](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)
に依存する図表と主張も削除します。

## Draft review

結果に観測、考察に理由、結論に依頼への答えを置きます。
[レビュー](change-review.md#review-and-recheck)の指摘を直し、影響する節と要約を再読します。

## Output

既定はMarkdownです。指定に応じて[Google Docs](README.md#installed-external-skill-handoffs)
または[Notion](../../plugins/notion-summary/skills/notion-summary/SKILL.md)に保存します。
[生データの保存](result-artifact-writeout.md)は実験側で扱います。
