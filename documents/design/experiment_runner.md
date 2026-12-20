# `experiment_runner` 設計方針
<!--
@dependency-start
contract reference
responsibility Documents `experiment_runner` 設計方針 for this repository.
upstream design README.md durable document index
upstream design ../experiments/gpu-admission-r5-source-packet.md fixes the ff97 managed lifecycle binding
@dependency-end
-->


この文書は、pip install した `experiment_runner` package を採用するプロジェクトでの推奨設計を定義します。
テンプレート本体は `experiment_runner` 実装を同梱しないため、この文書は利用側の module layout と contract の正本として扱います。

想定する surface は次です。

- `protocols.py`
- `runner.py`
- `resource_scheduler.py`
- `execution_result.py`
- `child_runtime.py`
- `monitor.py`
- `result_io.py`

現在の実行経路は 1 本です。

- scheduler は `StandardFullResourceScheduler` だけを使います。
- runner は `StandardRunner` だけを使います。
- completion の正本は `ExecutionResult` だけです。
- legacy な `int exit_code` 契約や複数 scheduler を新設することを禁止します。

## 1. 実験側が実装するもの

- `task(case, context)` は研究ロジックと case 結果 record の書込みだけを所有します。通常の payload は `StandardWorker` が `status="ok"` の `ExecutionResult` に、例外は child runtime が structured diagnostics に変えます。task が直接 `ExecutionResult` を返しても構いません。
- 実験側が case 列を `list[T]` に展開します。`resource_estimate(case) -> FullResourceEstimate` は必須で、同じ実装単位の `StandardWorker(..., resource_estimator=...)` を scheduler の `from_worker(...)` に渡します。
- `context_builder(case) -> TaskContext` が case の環境を作り、child 先頭の `initializer(context) -> None` が環境を反映します。JAX/XLA の設定は project-local helper から `context["environment_variables"]` に渡す。script に device や `XLA_*` を直接書かない。
- 起動前 skip が必要なときだけ `SkipController` を提供します。`should_skip(case, context) -> str | None` が理由を返したら child を起動せず `status="skipped"`。scheduler が完了後に `update(case, context, result: ExecutionResult)` を呼び、判定・内部状態は実験側が持ちます。

## 2. runner 側が引き受ける責務

runner は fresh spawn、timeout、terminate/kill/cleanup、親での completion 回収と未回収時の診断、環境反映と metadata、progress/monitor 通知を担当します。scheduler が worker slot、host memory、GPU と GPU memory/slot、CPU affinity を割り当てます。実験コードに重複実装しません。

## 3. 実験コードに残る最小構成

通常は `cases.py` が case 展開と resource estimate、`run.py` が task、context、任意の初期化/skip、実行と最終 summary を所有します。worker を追加する場合は topic 固有の resource model と validation を README または run plan に示します。

## 3.1 topic の公開入口

`experiments/<topic>/run.py --config experiments/<topic>/config.yaml --run-dir experiments/<topic>/result/<run-id>` は必要に応じて `--limit` / `--site` / `--day` などを受け、debug で単一 case を直接実行できます。checked-in `config.yaml` に worker 数、case 範囲、backend、dtype、timeout、allocator、feature flag、比較対象を置きます。

正式実行は `make experiment-smoke TOPIC=<topic>` と `make experiment-formal TOPIC=<topic>` から `tools/bin/agent-canon run-managed-experiment` を通します。topic alias も同じ境界を使います。request/manifest/report/pointer は実行 ID `(topic, variant, run_name)` を `agentcanon.experiment-run-identity/v2` の `identity` で持ちます。README に config、Make 入口、直接実行例、`result/<run-id>/{raw,summary}/` と主要 artifact、report/renderer の再生成コマンドを記載します。

## 4. 標準の組み立て方

from experiment_runner import StandardFullResourceScheduler, StandardRunner, StandardWorker

    worker = StandardWorker(
        task=run_case,
        resource_estimator=estimate_case,
        initializer=initialize_context,
    )
    scheduler = StandardFullResourceScheduler.from_worker(
        cases=cases,
        worker=worker,
        context_builder=build_context,
        skip_controller=skip_controller,
        resource_capacity=resource_capacity,
    )
    runner = StandardRunner(scheduler=scheduler)
    assert runner.run(worker) is None
    completion_results = tuple(completion.result for completion in scheduler.completions)

CLI は YAML、case 列、出力先/writer を初期化し、run ごとに 1 回だけ組み立てて最後に summary を書きます。runner の戻り値を completion とする wrapper や二番目の runner は追加しません。

## 5. `ExecutionResult` を正本にする

唯一の completion は `Scheduler.on_finish` と `StandardCompletion.result` が持つ `ExecutionResult` です。success/failure/skipped/timeout/signal/no completion を表します。一次診断は `status`、`failure_kind`、`message`、`raw_exit_code`、`signal_name`、`stdout`、`stderr`、`traceback`、`source`。framework 固有の解釈は後段で行います。

## 6. resource scheduler の責務

scheduler が `max_workers`、resource 割当、`runner_metadata`、環境と skip 更新を管理します。GPU case の `CUDA_VISIBLE_DEVICES` と `NVIDIA_VISIBLE_DEVICES` は scheduler が環境に入れ、worker label、CPU affinity、GPU slot は context と環境へ反映します。

## 7. 実験コード側でやってはいけないこと

直接 `Popen` を並べたり、独自 runner/scheduler/exit-code completion、process cleanup や partial-run resume を追加しないこと。

## 8. monitor

任意の `RuntimeMonitor` は `StandardRunner(..., monitor=...)` にだけ接続します。case start/finish、timeout、worker terminated、signal exit、no completion を観測し、別の pid registry/polling loop は作りません。
