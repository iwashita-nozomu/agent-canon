<!--
@dependency-start
contract reference
responsibility Documents Experiment Registry for this repository.
upstream design README.md durable document index
downstream implementation ../../tools/bin/agent-canon exposes the native command
@dependency-end
-->

# 実験の実行入口と識別

実験の正本は `experiments/<topic>/` と、プロジェクトが選んだ Make/Compose・CMake・ジョブスケジューラです。[固定テンプレート](../design/experiment-topic-template.md) の構成は維持します。

採用する正式実験では、topic、variant、run ID、設定、ソースの revision/変更、実行コマンド、必要な資源と出力先を既存の実験記録から辿れるようにします。短い診断や途中試行には登録も独立文書も不要です。AgentCanon 固有の登録表、事前許可、resource plan、実行ラッパーは要求しません。既存の registry は、そのプロジェクトが必要とする場合だけ維持します。

旧実行環境の移行では、既存の registry に記載された実コマンドをプロジェクトの入口に直接渡します。設定 snapshot、標準出力、結果ディレクトリはプロジェクトの producer が管理します。利用者の既存の実験・結果・データは移動・削除しません。

- ExperimentRunner が必要なプロジェクトは、ライブラリの公開 API を直接使います。AgentCanon は資源割当や provider の選択を行いません。

結果保持は [結果・ログ・可視化の規約](result-log-retention-and-visualization.md) に従います。
