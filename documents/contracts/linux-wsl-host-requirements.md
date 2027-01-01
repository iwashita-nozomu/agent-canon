<!--
@dependency-start
contract reference
responsibility Documents the Linux and WSL host assumptions for this template.
upstream design ../../CONTAINER_OPERATIONS.md canonical container and mount ownership
upstream design ../design/devcontainer/parent-devcontainer-policy.md devcontainer profiles
upstream design ../runtime/bootstrap-runtime.md shared runtime boundary
@dependency-end
-->

# Linux / WSL Host Requirements

[ホストでの導入](../runtime/bootstrap-runtime.md#what-is-installed-and-where)に必要なツールは配布元が定めます。
Linux と WSL では `agent-canon-sync.timer` が同期を起動します。
手動で同期する場合は `./bootstrap.sh --control-parent-root "$HOME" sync` を使います。

## プロジェクトの環境

ソースとビルド用の一時領域には Linux ファイルシステムを推奨します。
[コンテナ](../../CONTAINER_OPERATIONS.md)のビルダーと依存は利用するプロジェクトが管理します。
[開発用コンテナ](../design/devcontainer/parent-devcontainer-policy.md)の標準構成は作業領域と CPU です。
認証情報や GPU などへの追加アクセスは選択したプロファイルに従います。
