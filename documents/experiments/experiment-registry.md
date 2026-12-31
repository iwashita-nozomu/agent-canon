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

実行は `(topic, variant, run_name)` で識別します。再現に必要なコードの版と実行条件を
[保存した結果](result-log-retention-and-visualization.md)に結び付けます。
