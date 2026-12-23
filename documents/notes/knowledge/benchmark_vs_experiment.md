# Benchmark vs Experiment
<!--
@dependency-start
contract reference
responsibility Documents Benchmark vs Experiment for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


性能計測を始める前に benchmark と experiment のどちらを選ぶかを素早く判断するためのメモです。

## Benchmark を選ぶとき

同じマシン・同条件で、実装変更の前後差を切り分ける場合。

## Experiment を選ぶとき

次元・level・dtype の sweep、途中経過と timeout・OOM・worker 失敗の分類、
可視化・集計の再生成が必要な場合。中断時は理由を残し、出力を継ぎ足さず fresh run。

## この repo での置き場

いずれも topic に近い `experiments/`。汎用実行基盤は外部 `experiment_runner`。

## 判断の目安

まず知りたい差だけを測り、追加条件が必要なら experiment に広げます。

## 参照

[ベンチマーク方針](../../conventions/python/20_benchmark_policy.md)、
[配置規約](../../conventions/python/30_experiment_directory_structure.md)、
[実験運用規約](../../conventions/coding-conventions-experiments.md)。
