# paper-writing

<!--
@dependency-start
contract skill
responsibility Documents paper-writing for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable paper structure contract
upstream design prose-reasoning-graph.md prose graph diagnostics and rewrite handoff overlay
upstream design agent-canon-bootstrap.md registered-project shared-container command route
upstream design ../../documents/contracts/quarto-html-output.toml Quarto/Pandoc provider version
@dependency-end
-->

## Purpose

submission paper、thesis chapter、paper-style manuscript を、既存本文・根拠・構成メモから作成/改稿します。
paper-specific section contract と citation/evidence trace が必要な場合に使い、一般の scholarly note は `academic-writing` に委譲します。

## Working notes

必要な section だけを選び、paper の判断に役立つ情報は既存の draft、会話、project note
を再利用します。material claim の出典と、数式を読むための notation は本文または既存
source / note から追える状態にします。別の citation/evidence map、paragraph map、細かな
section contract は、実際の重複、欠落、順序の問題を解く場合だけ作ります。標準 section の
役割は次です。

- `abstract`: problem、method、main result、implication
- `introduction`: gap、contribution、paper map
- `related work`: known results と unresolved position
- `method`: 手法の定義、記号、主張に必要な仮定
- `results`: observations と measured outcomes
- `discussion`/`limitations`: interpretation、scope、claim boundary
- `conclusion`: contribution と next step

## Procedure

既存の draft、source、要求された section と claim から必要な執筆・根拠メモを
選びます。新しい論文や大きな構造変更では [structure-planning](structure-planning.md#before-prose)
を使って必要な section roles、claim/evidence 対応、figure/table の順序を決めます。
十分な構成がある箇所修正ではそれを再利用し、依頼された範囲と変更が及ぶ claim に絞ります。
細かな paragraph map は、実際の重複、欠落、順序の問題を解く場合だけ作ります。

Reader がたどる論理順で書き、section の役割が重なる場合は reverse outline
で整理します。必要なら section の順序と主題の一貫性を確認します。導入では背景、既知の
研究、残る問題、本研究の目的を提供済みの根拠でつなぎ、未提供の先行研究や数値を補作しません。
方法と結果には、主張を評価または再現するために必要な前提、条件、実際の値を記します。
結果は観測された事実として書き、解釈と先行研究との比較、限界は考察の役割として区別します。
図表にある値をすべて本文へ写さず、結論に必要な結果を説明します。段落では中心の論点とそれを
支える説明を対応させますが、同じ要約文を毎段落へ足す必要はありません。

これらは判断に必要な条件だけを記す一般原則です。特定の有意水準や臨床研究の設計・倫理情報を
全研究へ固定せず、理論・シミュレーション研究で該当しない手続きを要求したり推測したりしません。
日本語の文長・段落長を一律の合否基準にせず、言語、分野、投稿先の規定に合わせます。投稿形式が
Results と Discussion の統合を指定する場合は見出しを分けず、観測と解釈が区別できる形にします。
出力の明快さを理由に、反証、不都合な観測、重要な限界を削りません。

レビューは変更範囲と実際のリスクで選びます。作成・投稿段階の論文には material claim の根拠と
主要な reader risk を少なくとも一つの独立 review で確認します。構造上の断絶には
`document_flow_reviewer`、外部根拠には `citation_evidence_reviewer`、記号には
`notation_definition_reviewer`、推論の飛躍には `logic_gap_reviewer` を選びます。
docs-completeness review は複数 section や関連文書の網羅性が要求される場合だけ追加します。
箇所修正では影響を受ける claim とリスクだけを確認し、reviewer の人数を checklist にしません。

大きな構造修正を済ませてから line edit を行い、`tools/bin/agent-canon docs check` は選択された文書 check として使います。

論文でAIを使った場合は、利用箇所、検証、人が決めたことを記載します。
[AI Assistance](academic-writing.md#ai-assistance) を参照します。

## Start the writing task

新規 manuscript や大きな構造修正では、確定した section / figure outline に従います。
箇所修正では十分な既存構成を保ち、変更が及ぶ範囲だけを直します。選択した writing Skill
と、起動した review に限って native collaboration を使います。manuscript と figure は
project の既存 owner path に置きます。

ML/AI 原稿で venue 固有の助言が依頼された範囲に影響するときは、既に利用可能な
`$ml-paper-writing` の該当箇所を参考にできます ([source](https://github.com/Orchestra-Research/AI-Research-SKILLs/blob/main/20-ml-paper-writing/ml-paper-writing/SKILL.md))。
渡すのは既存の outline、claim/evidence、依頼された section、venue の必要情報に限ります。
部分改稿は指定箇所を保ち、外部 Skill による全文調査、追加文献探索、全章の書き直し、投稿準備を
起動しません。これらを依頼された場合は `literature-survey` と既存の paper-writing review を
組み合わせ、論文全体の成果物を作る範囲だけ実行します。外部 Skill の利用可能性を前提にせず、
新たな install も行いません。

この Skill の執筆品質を変える場合は [empirical-prompt-tuning](empirical-prompt-tuning.md)
の既存経路で、実際の出力を使った同条件の比較と独立 evaluator の証拠を選びます。文書整合検査や
引用レンダリングだけでは、執筆品質の改善を確認したことになりません。

## Citation rendering

When a paper needs formatted citations, keep the author-selected bibliography and
CSL style as local files and use Pandoc citation keys in the manuscript, such as
`[@source-key]`. Run Quarto's embedded Pandoc through the registered native
`quarto` tool route; manuscript, bibliography, and CSL paths are relative to the
registered project root. Keep output under the shared runtime's external tool
output directory rather than writing into the read-only project target. The route
uses the author-selected output format and preserves Pandoc's native exit status
and diagnostics:

``` bash
# Choose a new output filename for each render.
OUTPUT=/var/lib/agent-canon/runtime/tool-output/paper.html
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$PROJECT_ROOT" quarto -- \
  pandoc "$MANUSCRIPT" \
  --citeproc \
  --bibliography "$BIBLIOGRAPHY" \
  --csl "$CSL_STYLE" \
  --to "$FORMAT" \
  --standalone \
  --output "$OUTPUT" \
  --fail-if-warnings
```

`BOOTSTRAP` and `COMMON` use the existing [AgentCanon bootstrap route](agent-canon-bootstrap.md),
and `PROJECT_ROOT` is the registered paper project. Keep bibliography and CSL
paths local; source discovery or DOI metadata retrieval remains with
`literature-survey`. A non-zero result or citeproc warning is a failed render,
including an unresolved citation key; preserve the native output instead of
normalizing it through a custom parser. Citeproc handles bibliographic lookup
and formatting only: claim support, limitations, and citation/evidence review
remain with the existing paper-writing notes and reviewer.

## Boundary

文献探索自体は `literature-survey`、一般 academic prose は `academic-writing`、rebuttal/report の evidence traceability は `report-writing` を追加します。
未使用の section/reviewer を checklist のためだけに要求しません。
