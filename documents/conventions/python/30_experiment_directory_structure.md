# 実験ディレクトリ構成
<!--
@dependency-start
contract policy
responsibility Documents 実験ディレクトリ構成 for this repository.
upstream design ../README.md convention index
@dependency-end
-->


この章は、このリポジトリで experiment をどこへ置くかを定めます。
研究の問い、数式、比較設計、段階的改造の手順は [agents/skills/research-workflow.md](../../../agents/skills/research-workflow.md) を正本とします。

## この文書の読み方

topic と成果物の配置を扱います。問い・比較設計は
[research-workflow](../../../agents/skills/research-workflow.md) が正本です。

## 要約

汎用実行基盤は pip 導入の `experiment_runner`、固有コードと成果物は
`experiments/<topic>/`。中断した run を継ぎ足さず fresh run で完了させます。

## 規約

役割とパスは [topic の設計正本](../../design/experiment-topic-template.md) に従います。

### 1. 役割分担

subprocess・resource 予約・GPU 環境・context は `experiment_runner`、ケースと CLI は topic 側。

### 2. topic ごとの配置

`experiments/<snake_case_topic>/` に README、`cases.py`、`config.yaml`、`run.py`、
`visualization.py`、`report/`、`result/` を置きます。

### 3. 推奨レイアウト

scaffold と `registry.toml` は上記設計正本を参照します。

### 4. どこへ何を置くか

- `cases.py` は case 展開・`resource_estimate(case)`、`run.py` は `main::main`・runner・最終 summary、
  `visualization.py` は topic 固有描画。既定で notebook を生成しません。
- README または note から定式化と比較対象へ辿れるようにします。
- `result/<run-id>/raw/` は raw JSON/JSONL・dump、`summary/` は集計 JSON/JSONL・HTML・SVG・manifest。
  JSONL の progress は resume の正本ではなく、成果物は `.gitignore` で管理します。
- 本文は `report/<run-id>.md`、複数 run の考察は `documents/notes/experiments/<topic>.md`。
  root の `reports/`、安定ライブラリ、テストに混ぜません。

### 4.5 naming

run・registry・設定・入口は [実験運用規約](../coding-conventions-experiments.md) に従います。

### 5. テスト

汎用 runtime のテストは外部 package 側。topic 固有の保証は、対応する挙動を通して検証します。

### 6. `main` への統合

branch、commit、設定、論文、結果参照は [Branch Scope](../../operations/BRANCH_SCOPE.md#experiment-topic-branch-scope) を参照します。

## 補足

別の `python/experiment/` package は作りません。

## 更新手順

変更範囲に応じて [ベンチマーク方針](./20_benchmark_policy.md) と
[実験運用規約](../coding-conventions-experiments.md) も同期します。
