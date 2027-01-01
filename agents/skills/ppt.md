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

## Purpose

PowerPoint（PPT/PPTX）の新規作成・修正を担当します。Google Slides は[既存の連携先](README.md#installed-external-skill-handoffs)、編集・描画は既存のツールを使います。

## 構成

依頼、聴衆、元資料、テンプレートから[構成](structure-planning.md#before-prose)を決めます。何を何のために変更・比較したか、条件・指標・結論を明確にし、実験ごとに目的→方法→全体結果→具体例へ進みます。モデルの入出力・構造・学習方法、データの意味・期間・評価に必要な説明は[報告の方法](report-writing.md#method-and-data)から選びます。
実測結果は[原図](report-writing.md#evidence-figures)を使い、不足なら元実験の可視化コードから生成します。PPT上で実測図を作り直しません。

## 発表スライド

- 1ページ1論点。見出しと最も目立つ図が主張を伝えるように、入力・処理・出力、比較対象を波形・グラフ・関係図・短文・式で示します。箱、表、記号の羅列にしません。
- タイトル、フォント、色、ページ番号、既存の書式を踏襲します。文字は必要な説明を残して簡潔にし、重要度に合う大きさを選びます。図は[可視化](code-visualization.md)に従います。
- 必要な数式はPowerPointの編集可能なネイティブ数式を用い、不要な記号の置換を避けます。原図の比率、軸、単位、比較条件を保ちます。参考文献はフッター、理解に必要な条件は本文に置きます。

## レビュー

初見の聴衆として全体→各ページ→全体を読み、論理・方法・比較・結論が伝わるまで反復します。曖昧・冗長な文章は単に削らず、論点に合う図や短文・式に置き換えます。不要な但し書きや付録への誘導は省きます。
変更スライドと共有レイアウトの影響先をレンダーし、可読性・はみ出し・書式・比較数値・出典を直して資料を返します。

## PowerPoint comments

[OfficeCLI](README.md#officecli) で legacy comments と modern threads の両方を読みます。

```bash
officecli query deck.pptx comment --json
officecli query deck.pptx modernComment --json
officecli get deck.pptx '/slide[1]/modernComment[1]' --depth 1 --json
```

`get` には query の返すパスを使います。返信・解決状態は親スレッドから読み、変更は依頼範囲に従います。

## Upstream reuse

PowerPoint guidance adapts [OpenAI's slides skill at e6afb0d](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/SKILL.md).
Copyright (c) Microsoft Corporation. Licensed under [Apache 2.0](../../LICENSE);
[upstream license](https://raw.githubusercontent.com/openai/skills/e6afb0d74cc75d220df2faf3dd6c635c2dc6a108/skills/.curated/slides/LICENSE.txt).
AgentCanon modifications: provider-neutral routing, source/storyboard integration, and shared design and validation ownership.
