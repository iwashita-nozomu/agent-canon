<!--
@dependency-start
contract reference
responsibility Defines the host layout contract for repositories run on a server.
downstream design ../tools/html_artifact_access.md documents remote HTML access
@dependency-end
-->

# Server Host Contract

[Linux・WSL ホスト](linux-wsl-host-requirements.md)の開発環境では、作業領域とリポジトリの保管先を分けます。
コンテナを使う場合のソケットと実行時状態はローカルに置きます。
ファイルシステムの特性が影響する場合は `findmnt -T <path> -no FSTYPE,SOURCE` で保存先を確認できます。

ホストに固有の値は[非公開の構成記録](../../templates/documents/server_host_inventory.template.md)と
[実行環境の設定](../../templates/documents/server_runtime_layout.template.toml)で扱います。
GitHub への操作は[認可済みの接続](../../agents/internal-routines/github-connected-work.md)を使います。

[リモート実行](remote-execution-repo-contract.md) と [HTML 閲覧](../tools/html_artifact_access.md)にはそれぞれの接続方法があります。
