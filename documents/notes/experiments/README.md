# Experiment Notes
<!--
@dependency-start
contract reference
responsibility Documents Experiment Notes for this repository.
upstream design ../README.md notes lifecycle index
@dependency-end
-->


このディレクトリには、`main` から辿れる形で残しておきたい実験メモを置きます。
1 回の run に対応する一次 report は `experiments/report/` に置き、このディレクトリは複数 run をまたぐ要約、比較、知見整理に使います。

研究の問い、比較設計、claim 更新は [agents/skills/research-workflow.md](../../../agents/skills/research-workflow.md) を参照してください。
準備、実装、静的チェック、実行、結果レポートの標準手順は [agents/skills/experiment-lifecycle.md](../../../agents/skills/experiment-lifecycle.md) を参照してください。
批判的レビューの観点は AgentCanon standalone では
[documents/experiments/experiment-critical-review.md](../../experiments/experiment-critical-review.md)、template roots では
`vendor/agent-canon/documents/experiments/experiment-critical-review.md` を参照してください。
実験レポートの構成と体裁は AgentCanon standalone では
[documents/experiments/experiment-report-style.md](../../experiments/experiment-report-style.md)、template roots では
`vendor/agent-canon/documents/experiments/experiment-report-style.md` を参照してください。

## 基本ルール

事例を topic・日付・比較・run で区切り、raw や巨大ログは複製しません。Partial は停止理由と
再実行判断だけ。過去メモの補足は `Addendum:` / `Correction:`。

## 推奨構成

[REPORT_TEMPLATE.md](REPORT_TEMPLATE.md) を使い、問い・条件・結果・限界・根拠と次の判断を揃えます。

## 最低限残すもの

問い、定式化、比較対象、run、source artifact、主要指標、要約、解釈と限界、次の action。

## Result Links

対応する run report と result directory にリンクし、[結果保存規約](../../experiments/result-log-retention-and-visualization.md)
と [final JSON](results/README.md) に従います。

## In-Worktree Drafting

本文の行き先は `documents/notes/experiments/<topic>.md`。逐次 action log は worktree note、
比較条件・数式・変更意図・観測はここに要約します。
