<!--
@dependency-start
contract template
responsibility Provides the canonical planning and provenance README for an experiment topic.
upstream design ../../../documents/experiments/README.md experiment directory and registry route.
upstream design ../../../documents/design/experiment-topic-template.md single-source topic scaffold and result layout.
upstream design ../../../documents/operations/annex.md pointer/payload boundary and native annex operation readback.
upstream implementation ../../../tools/runtime/dispatch/agent-canon/src/annex_retention.rs explicit raw retention owner.
downstream implementation ./provenance.toml records machine-readable plan and provenance.
downstream implementation ./run.py provides the runnable topic scaffold and atomic summary publication.
@dependency-end
-->

# <Experiment topic>

問い・仮説・比較・結果の解釈は実験担当が定義します。共通 scaffold は実行ID、出力、終了・失敗状態と来歴を管理します。

## Reader Map

実行前に `provenance.toml` へ仮説・ケース・観測・資源を記録します。
`run.py` が集約・公開、`cases.py` がケース実行、`visualization.py` が描画を担当します。

## Topic files

```text
experiments/<topic>/
├── .gitignore
├── README.md
├── provenance.toml
├── run.py
├── cases.py
├── visualization.py
├── config.yaml
├── report/
│   └── .gitkeep
└── result/
    └── .gitkeep
```

## 実行契約

topic は `tools/bin/agent-canon run-managed-experiment` から呼び出します。topic の `run.py` を
直接起動せず、caller が `EXPERIMENT_RUN_DIR`、`EXPERIMENT_RUN_MANIFEST`、
`EXPERIMENT_VARIANT` を設定した managed route を使います。

一回の結果は `result/<run-id>/` に作成し、生結果と要約を必ず次の二つへ分けます。

```text
result/<run-id>/
├── raw/                         # case worker が生成する生結果; 通常 Git では ignore
└── summary/                     # runner が atomic に公開する compact 要約・証跡
    ├── summary.json
    ├── cases.jsonl
    ├── artifact-manifest.json
    ├── config_snapshot.json
    ├── provenance_snapshot.toml
    ├── environment.json
    ├── visualization-status.json  # rendering was requested
    └── failure-evidence.json     # failure/incomplete のとき
```

未要求の描画状態は `summary/summary.json` だけに記録します。

worker は `EXPERIMENT_RAW_DIR` または runner が解決した `raw/` に書きます。
`summary/summary.json`・`summary/cases.jsonl` に run root の代替は作らず、要約は atomic に公開して digest を確認します。

## 計画・実行・結果解釈の境界

- `provenance.toml` に問い・仮説・ケース・観測先・指標・比較・期待機序・手順・資源・入力／環境・停止条件を記録します。
  観測先は記録先であり、結果の閾値・採否・レビューは実行条件にしません。
- `success`、`failed`、`blocked`、`incomplete`、exit status、artifact readback は実行の証拠であり、研究結果の判定ではありません。
- 研究上の解釈は担当者が報告に記録します。producer が宣言した成果物だけを要求し、追加の指標・ファイル名を全実験に課しません。

## 可視化

必要な場合だけ `visualization.py` の `render(run_dir, template_dir)` を実装し、所定の出力先へ書きます。
`EXPERIMENT_RUN_VISUALIZATION=1` で renderer がなければ `blocked`。既定では notebook・共通 `artifact_*` module は生成しません。

## 再現性と保持

設定・実行の来歴は `provenance.toml` と summary に記録します。生結果は通常 Git に入れず、稼働中の入力・raw・ログは保全します。
終了と証拠確定後に [保持規約](../../documents/experiments/result-log-retention-and-visualization.md) と
[annex 手順](../../documents/operations/annex.md) に従います。Git push は payload の転送ではありません。
外部転送がなければ local-only と明記し、未指定 remote へ公開・同期しません。
