<!--
@dependency-start
contract reference
responsibility Documents Remote Execution Repo Contract for this repository.
@dependency-end
-->

# Remote Execution Repo Contract

SSH 先の既存環境で、プロジェクトが所有する実行入口（Make・Compose・スケジューラ等）を使用します。
接続先と入力・実行条件は利用者が指定し、実行時に解決したソースと依存版、コマンド、結果の取得先を記録します。

設定例は [templates](../../templates/documents/README.md#remote-execution) を参照してください。
