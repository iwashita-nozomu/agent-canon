# ppt

<!--
@dependency-start
contract skill
responsibility Owns PowerPoint presentation structure, evidence, native authoring and rendered review.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/experiments/experiment-report-style.md evidence-bearing presentation style
upstream design code-visualization.md selected diagram rendering owner
upstream design structure-planning.md outline before prose
upstream design report-writing.md report evidence figures owner
downstream implementation ../../.codex/personal/skills/ppt/SKILL.md runtime discovery adapter
@dependency-end
-->

## Purpose / Activation

PowerPoint（PPT/PPTX）の新規作成・修正を担当します。Google Slides は[既存の連携先](README.md#installed-external-skill-handoffs)、Markdown deck は既存 renderer を使います。操作は既存の editor / library に任せます。

## Sources and storyboard

依頼、聴衆、元資料、既存テンプレートを読み、[構成](structure-planning.md#before-prose)を先に決めます。何を何のために変更・比較したか、基準・指標・条件、得られた結論を明確にします。実験ごとに目的→方法→全体結果→対象別の傾向→具体例の順を基本とし、個別修正では周囲の流れを保ちます。[実験レポート規約](../../documents/experiments/experiment-report-style.md)の根拠・限界を引き継ぎます。

手法を説明するのに必要なモデル入出力とその設計理由、数式・構成・学習、データの意味・前処理・評価期間を[報告の方法](report-writing.md#method-and-data)から選びます。実測結果は[原図](report-writing.md#evidence-figures)を使い、不足なら元実験の可視化コードから生成し、PPT内で再作図しません。

## Slide design and PowerPoint authoring

- 1ページ1論点。主張が見出し・主図から伝わる構成とし、入力・処理・出力や比較の意味を波形・グラフ・関係図・短文・式で示します。箱や表、記号の羅列にしません。
- 既存のタイトル・書式・ページ番号・レイアウトを踏襲し、新規ならグリッド・文字階層・余白を整えます。テーマ指定は `$theme-factory`、図は[可視化](code-visualization.md)または `$imagegen` に委ねます。
- 数式はPowerPointのネイティブ数式として編集可能にし、通常文や数式画像で代替しません。原図の縦横比を保持し、軸・単位・比較条件を示します。参考文献はフッター、理解に必要な条件は本文に置き、不要な但し書きや付録への誘導は省きます。[日本語推敲](../internal-routines/verification-result-structuring.md#japanese-revision)を行います。

## PowerPoint comments

Use the [shared OfficeCLI](README.md#officecli) to read legacy comments and modern threads.

``` bash
officecli query deck.pptx comment --json
officecli query deck.pptx modernComment --json
officecli get deck.pptx '/slide[1]/modernComment[1]' --depth 1 --json
```

Use paths returned by the query for `get`; the last command illustrates a thread
on slide 1. Modern thread nodes include replies as children and the thread's
`resolved` state; resolution belongs to the parent thread, not individual replies.
Retain slide/path, author, text, replies, and resolution when reporting review
feedback. A legacy-comment query alone cannot establish that all feedback was
read. These commands inspect comments; changing replies or resolution requires
the requested editing scope.

## Layout review and closeout

初見の聴衆の視点で全体→各ページ→全体と読み直し、何の問題・手法・データ・比較・結論か伝わらない箇所を特定します。曖昧・冗長な説明は単に削らず、伝える論点に即した短文・式・図へ置き換え、分かりにくさが解消するまで反復します。新規・変更の影響先は実際にレンダーし、はみ出し・重なり・書式・可読性、論理順序・比較数値・出典も確認します。修正後は再レンダーし、未確認箇所は報告します。

資料と確認結果を返します。作成元は新規作成や再現性を求める場合に添え、既存資料の通常修正では不要です。

## Upstream reuse

PowerPoint guidance adapts [OpenAI's slides skill at e6afb0d](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/SKILL.md).
Copyright (c) Microsoft Corporation. Licensed under [Apache 2.0](../../LICENSE);
[upstream license](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/LICENSE.txt).
AgentCanon modifications: provider-neutral routing, conditional helper use,
source/storyboard integration, and shared design and validation ownership.
