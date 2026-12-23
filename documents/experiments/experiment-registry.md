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

実験ごとに、topic、variant、run ID、設定、ソースの revision/変更、実行コマンド、割当資源、出力先をプロジェクトの記録へ残します。AgentCanon 固有の登録表、事前許可、resource plan、実行ラッパーは要求しません。既存の registry は、そのプロジェクトが必要とする場合だけ維持します。

旧実行環境の移行では、既存の registry に記載された実コマンドをプロジェクトの入口に直接渡します。設定 snapshot、標準出力、結果ディレクトリはプロジェクトの producer が管理します。利用者の既存の実験・結果・データは移動・削除しません。

- MSM、project_template、docomo-peak-mpc、time-series-control-experiments は既に project-owned の入口を持ちます。
- docomo-school-models は旧 vendored AgentCanon を pin しているため、pin を更新するとき、`experiment-smoke/formal` の中央 runner、docker-run、devcontainer-render、CI の中央 preflight をプロジェクト入口へ置き換えます。
- ExperimentRunner が必要なプロジェクトは、ライブラリの公開 API を直接使います。AgentCanon は資源割当や provider の選択を行いません。

結果保持は [結果・ログ・可視化の規約](result-log-retention-and-visualization.md) に従います。
