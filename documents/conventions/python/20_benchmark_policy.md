<!--
@dependency-start
contract policy
responsibility Documents ベンチマーク方針 for this repository.
upstream design ../README.md convention index
@dependency-end
-->

# ベンチマーク方針

この章は、このリポジトリで行う短時間の性能計測を対象にします。
研究目的、定式化、比較対象、記録方法の正本は [agents/skills/research-workflow.md](../../../agents/skills/research-workflow.md) を参照します。

## 要約

単一マシンで同条件の比較は benchmark、条件探索や一連の進捗・失敗記録は experiment。

## 規約

研究の比較設計は [research-workflow](../../../agents/skills/research-workflow.md) が正本です。

### 1. 位置づけ

前後比較、スケーリング、性能退行の検知。

### 2. 配置

対象に近い `experiments/<topic>/benchmarks/` または `benchmark_*.py`。
階層化済みなら `experiments/<area>/<topic>/benchmarks/`。複数 topic の実需なしに
`python/benchmark/` を新設せず、実行・GPU の汎用部は `experiment_runner` に任せます。

### 3. 実装スタイル

入口は `benchmark_*.py` または `run_*_benchmark*.py`。問い・比較対象・主要指標を計測前に
note に置き、JSON 化できる `dict[str, Any]` に時刻、実装、条件、値、単位を含めます。
JAX の warmup・compile の扱いを明記し、異常を集計から黙って落としません。

### 4. 中断

timeout 回復や部分保存は必須にせず、止まったら出力へ継ぎ足さず fresh run。

### 5. 出力

JSON は topic の結果ディレクトリ、比較用の代表結果だけを `documents/notes/` に置きます。

### 6. Benchmark と Experiment の境界

sweep・失敗分類・JSONL の逐次保存が必要なら experiment。
[用途の例](../../../documents/notes/knowledge/benchmark_vs_experiment.md) を参照します。

## 更新手順

配置変更は [実験ディレクトリ構成](./30_experiment_directory_structure.md)、
共通運用変更は [実験運用規約](../coding-conventions-experiments.md) と同期します。

## 検証

- この文書の規範表現は `agent-canon check-convention-compliance` の convention assertions inventory で確認します。
