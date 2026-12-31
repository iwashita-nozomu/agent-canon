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

この文書は、repository 作業、Docker build、VS Code dev container を使う
Linux / WSL2 host の前提を定めます。Python と Make の要件は project の build が
所有します。macOS と native Windows は対象外です。

## この文書の読み方

Git、Linux filesystem 上の workspace、選択した project workflow が使う場合の container
builder を基本要件とします。optional capability は実際に使う owner に従います。
devcontainer の詳細は [`CONTAINER_OPERATIONS.md`](../../CONTAINER_OPERATIONS.md) と
[parent devcontainer policy](../design/devcontainer/parent-devcontainer-policy.md) を参照します。

## 1. 対象

- Linux host
- WSL2 Linux distribution
- project dev container を build または利用する workspace

## 2. 必須

- 作業中の repository を Linux filesystem 上に置く
- 現在の shell から Git を使える
- 選択した project workflow が container を使う場合は Docker または Podman を使える
- workspace root を決める。template の既定値は `/mnt/l/workspace`
- AgentCanon 自動同期を使う場合に systemd user manager を使える

Project の build tool は project 自身が宣言します。confidential local Git repository と
operator material は repository tree の外に置きます。選択した session に限り、明示設定した
host directory を `AGENT_CANON_SECRET_DIR` で渡せます。

## 3. 推奨

WSL workspace、Docker state、build cache、Codex state、SSH material は Linux filesystem 側に
置きます。対象 workflow に必要な場合は Git identity と host GitHub authentication を設定します。
confidential local material は `AGENT_CANON_SECRET_DIR` だけを受け渡し経路にします。

## 4. WSL2 Rule

WSL2 はサポート対象です。repository は distro の Linux filesystem 側に置くことを推奨します。
Windows drive mount は I/O、permission、symlink、case sensitivity に差があるため既定 workspace
にはしません。

## 5. Docker / Container Requirement

選択した project が宣言する container builder を使います。AgentCanon 公開 runtime image は
`linux/amd64` と `linux/arm64` を OCI index で提供します。標準 AgentCanon sync はローカル image
build を要求しません。

## 6. Dev Container / VS Code Requirement

project-owned devcontainer の既定は workspace-source-only です。Host credentials、SSH、Docker
socket、secret、GPU access、host runtime state は opt-in capability とします。CPU-only が既定です。
profile、mount、capability validation は上記二つの owner document が定めます。

## 7. GPU Requirement

GPU は必須ではありません。project は既定の CPU path を使えます。明示的な GPU profile とその
validation は選択した project と devcontainer owner が定めます。

## 8. Codex / Agent Requirement

AgentCanon shared tool runtime は source clone の `bootstrap.sh` が install / sync します。
parent project devcontainer はその installer や fallback ではありません。GitHub 操作は host
workflow とその authentication が担当します。container への credential や socket の forward は
対応する optional profile を選んだ場合に限ります。

Linux / WSL 自動同期は `agent-canon-sync.service` と `agent-canon-sync.timer` を使います。
systemd user manager がなければ自動 schedule は利用できませんが、one-shot sync は利用できます。

## 9. 置き場の原則

workspace と host-owned state を project data と分けます。Template document の host-global copy を
正本にしません。optional mount と forwarding は各 profile owner に従います。

## Related

- [Server host contract](server-host-contract.md)
- [Remote execution repository contract](remote-execution-repo-contract.md)
