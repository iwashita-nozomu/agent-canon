# `experiment_runner` 設計方針
<!--
@dependency-start
contract reference
responsibility Documents `experiment_runner` 設計方針 for this repository.
upstream design README.md durable document index
@dependency-end
-->

外部パッケージ `experiment_runner` を採用するプロジェクトでは、実験がケース固有の計算と結果の解釈を、
パッケージがワーカーの割り当てと終了処理を担当します。

## 実行と結果

`StandardWorker` にケースの計算と資源見積もりを渡します。
`StandardFullResourceScheduler.from_worker` が必要な資源と実行環境を割り当てます。
GPU の可視性や CPU の割り当てはスケジューラに従います。

`StandardRunner.run(worker)` の実行結果は `scheduler.completions` の各 `completion.result` から取得します。
`ExecutionResult` の状態と診断で、計算の失敗とプロセスの中断を区別できます。
監視が必要な場合は `StandardRunner` の `monitor` に `RuntimeMonitor` を渡します。

プロジェクトの[実行入口](../experiments/experiment-registry.md)が、ケースごとの結果を[保存](../experiments/result-log-retention-and-visualization.md)します。
