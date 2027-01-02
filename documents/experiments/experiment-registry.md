<!--
@dependency-start
contract reference
responsibility Documents Experiment Registry for this repository.
upstream design README.md durable document index
downstream implementation ../../tools/bin/agent-canon exposes the native command
@dependency-end
-->

# 実験の実行入口と識別

実験の入口はプロジェクトの Make、Compose、CMake またはスケジューラです。
[トピック](../design/experiment-topic-template.md)から実行コマンドを参照し、既存の登録表がある場合はその定義を使います。

[結果の保存先](result-log-retention-and-visualization.md)は `experiments/<topic>/result/<run-id>/` です。
系列ごとに最新結果を更新する `update-latest-result` は、保存済みの `(topic, variant, run_name)` で実行を識別します。
