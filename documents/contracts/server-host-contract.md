<!--
@dependency-start
contract reference
responsibility Defines the host layout contract for repositories run on a server.
downstream design ../tools/html_artifact_access.md documents remote HTML access
@dependency-end
-->

# Server Host Contract

この文書は、日常の repository 作業に使う server host の契約です。
[Remote execution contract](remote-execution-repo-contract.md) は SSH 経由で特定の実行を
受ける host を扱います。Python と Docker は選択した layout が使う場合だけ host requirement
になります。

## この文書の読み方

Inventory と layout で、この repository に必要な host path、mount、tool を特定します。
Project の実行は project owner が担当します。

## 対象

- Main development host
- nested Codex session または選択した Docker build を実行する host
- bare repository、shared workspace、mirror hook を持つ host

## 必須

- repository 操作に使う Git が利用できる
- 利用する bare repository root と workspace root が定まっている
- host-local state の Linux filesystem path が定まっている
- `origin` push、mirror hook、artifact root の owner が文書化されている

Codex、Python、container builder は host layout で必要と宣言した場合に限り必須です。

## 推奨

Docker state と build cache は local Linux filesystem に置きます。Host path は
`vendor/agent-canon/templates/documents/server_host_inventory.template.md`、runtime path は
`vendor/agent-canon/templates/documents/server_runtime_layout.template.toml` に記録します。

## Storage Rule

Bare repository root と workspace root は分けます。Network share に repository data を置く場合も、
Docker state と socket は local に置きます。Container state の永続先を決めます。

## Container Runtime Rule

Native AgentCanon command は Docker を要求しません。選択した host layout が Docker builder を使う
場合は、現在の shell から `docker version` と設定済み socket を使えることを確認します。
Project-owned `docker-build-check` は project test runner が担当します。

## Remote Browser Artifact Rule

Remote report は [HTML Artifact Access](../tools/html_artifact_access.md) の SSH と loopback route
に従います。

## WSL / Shared Mount Rule

WSL2 を使えます。Permission、symlink、case sensitivity、I/O に関係する場合は、local Linux
filesystem と shared mount を区別して記録します。

## Git Rule

Canonical GitHub remote と authentication owner を記録します。PR 操作は
[GitHub connected work](../../agents/internal-routines/github-connected-work.md) に従います。

## Validation

選択した host layout が宣言する path と tool を確認します。Filesystem type が layout に影響する
場合は `findmnt -T <path> -no FSTYPE,SOURCE` を使います。Container builder は layout で選択した
場合だけ確認します。

```bash
make docker-build-check
make docker-build-check-host-docker
```

## Related

- [Linux and WSL host requirements](linux-wsl-host-requirements.md)
- [Remote execution repository contract](remote-execution-repo-contract.md)
- `vendor/agent-canon/templates/documents/server_host_inventory.template.md`
- `vendor/agent-canon/templates/documents/server_runtime_layout.template.toml`
