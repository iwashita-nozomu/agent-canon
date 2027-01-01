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

依頼への答えと[根拠](../internal-routines/verification-result-structuring.md#structure-before-writeout)を整理し、[構成](structure-planning.md#before-prose)を決めます。[根拠図](#evidence-figures)を用意し、[本文](long-form-writing.md)を書きます。

実験ではブランチの起点・目的・差分を明示します。仮定は[予備検討](academic-writing.md#mathematical-preliminary-preparation)、AI利用は[AI Assistance](academic-writing.md#ai-assistance)を参照します。

## Evidence figures

主張を伝える[結果図](result-visualize.md#chart-families)や[構造図](code-visualization.md)を選びます。[原図](../../documents/experiments/result-log-retention-and-visualization.md#retention-rules)を再利用し、必要なら保存済み結果から作ります。

## Numerical and runtime results

数値結果を先に示し、実行時の結果が関係する場合は続けて記します。[取り下げた実験](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)に依存する図や主張も除きます。

## Method and data

主張を再現するために必要な方法とデータを、実際の実装と照らして本文で説明します。共有する前提は定義元を参照します。

## Draft review

結果に観測、考察に理由、結論に答えを置きます。[レビュー](change-review.md#review-and-recheck)で指摘を直し、影響した節と要約を再読します。

## Output

既定はMarkdown。指定時は[Google Docs](README.md#installed-external-skill-handoffs)または[Notion](../../plugins/notion-summary/skills/notion-summary/SKILL.md)を使い、[生データ](result-artifact-writeout.md)は実験側で扱います。
