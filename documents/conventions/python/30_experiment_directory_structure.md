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

## 規約

### 1. 役割分担

共通 protocol、subprocess、scheduling、GPU env、context は外部 `experiment_runner` に置きます。topic 専用ケース、CLI、研究ロジックと出力は `experiments/<topic>/`。

### 2. topic ごとの配置

正式な実験 topic 名は snake_case。既存の topic README と設定から実行入口・定式化・比較を辿ります。短い検証や途中試行のための topic は新設しません。[template の構成](../../design/experiment-topic-template.md#target-structure)に従います。

### 3. 推奨レイアウト

`experiments/<topic>/{README.md,cases.py,config.yaml,run.py,visualization.py,report/,result/}`。registry は既存運用で必要な場合だけ維持。report/result の scaffold は `.gitkeep` を使用。

### 4. どこへ何を置くか

- case 調整と `resource_estimate(case)` は `cases.py`、`main`・runner・最終 summary は `run.py`、結果を読む可視化は `visualization.py`（既定 notebook なし）。
- `result/<run-id>/raw/` は JSON/JSONL/dump、`summary/` は compact JSON/JSONL、HTML/SVG、manifest。生成物は ignore し、library/test に混ぜません。JSONL は run progress であり resume input ではなく、停止後に継ぎ足しません。
- 正式結果は既存の[実験報告](../../experiments/experiment-report-style.md)にまとめます。複数 run の結論も既存報告で足りるなら別ノートを作りません。

### 4.5 naming

run 名、registry、コマンド、設定、結果の契約は [実験運用](../coding-conventions-experiments.md)。

### 5. テスト

汎用 runtime は外部 package、topic の保証は対象挙動を通す検証が担当。

### 6. `main` への統合

実験 branch、保存する commit・設定・論文・結果参照は [Branch Scope](../../operations/BRANCH_SCOPE.md#experiment-topic-branch-scope)。

## 補足

独立の `python/experiment/` は新設せず、共通実行は既存 package を使います。

## 更新手順

配置・運用が変われば [benchmark](20_benchmark_policy.md) と [実験運用](../coding-conventions-experiments.md) の該当境界を合わせます。
