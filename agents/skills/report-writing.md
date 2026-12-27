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

実験の目的・比較・結果・結論を伝えるために必要な[結果図](result-visualize.md#chart-families)や[構造図](code-visualization.md)を選びます。既存原図を優先し、不足は実験側の既存可視化経路で保存済み結果から生成します。必要な根拠が得られない場合だけ再実行し、数値や文章で十分なら図を増やしません。

論文・発表で再利用できる原図の実ファイルを用意し、本文の該当主張から原図・出典を辿れるようにします。[保管・公開規約](../../documents/experiments/result-log-retention-and-visualization.md#retention-rules)に従います。

## Numerical and runtime results

数値結果を先に出し、同じ実行の処理時間・アーキテクチャと測定上の制約を続けます。[取り下げた実験](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)に依存する図表・主張も削除します。

## Method and data

実際の実装・設定と照合し、方法を再構成できる粒度で本文に示します。モデルは数式、全入力要素と出力の意味・次元・単位・正規化、NN なら全層の接続・形状・活性化を示します。データは出典・対象・観測期間・取得可能時点・加工・学習/検証/評価の分割（時系列なら期間と順序）、学習は学習対象・教師生成・損失・学習条件、推論は出力から制御等の意思決定までを説明します。適用しない項目を増やさず、コードへの参照だけで方法の説明を代替しません。

## Draft review

結果に観測、考察に理由、結論に答えを置きます。[レビュー](change-review.md#review-and-recheck)で指摘を直し、影響した節と要約を再読します。

## Output

既定はMarkdown。指定時は[Google Docs](README.md#installed-external-skill-handoffs)または[Notion](../../plugins/notion-summary/skills/notion-summary/SKILL.md)を使い、[生データ](result-artifact-writeout.md)は実験側で扱います。
