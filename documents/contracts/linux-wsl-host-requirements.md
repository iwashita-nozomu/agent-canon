<!--
@dependency-start
contract reference
responsibility Documents Linux / WSL Host Requirements for this repository.
upstream design ../../CONTAINER_OPERATIONS.md canonical container and mount ownership policy
upstream design ../design/devcontainer/parent-devcontainer-policy.md default and optional profile contract
upstream design ../runtime/bootstrap-runtime.md shared runtime and project dependency ownership boundary
@dependency-end
-->

# Linux / WSL Host Requirements

この文書は、この template を日常利用する host の前提条件をまとめます。
対象は Linux と WSL2 です。macOS や純 Windows native は正本対象にしません。

## この文書の読み方

新規 host は対象と必須条件から確認し、使う profile の章だけ参照します。

## 1. 対象

Ubuntu などの Linux または WSL2 の開発 host。macOS・Windows native は対象外です。

## 2. 必須

- Linux filesystem 上で作業できること
- `git` が使えること
- `python3` が使えること
- `make` が使えること
- `docker` か `podman` の少なくとも 1 つが使えること
- AgentCanon 自動同期を使う場合は、Linux / WSL の systemd user manager が使えること
- repo workspace を置く path が決まっていること

この template の既定は次です。

- workspace root:
  - `/mnt/l/workspace`
- optional confidential local Git / secret root:
  - configured per shell with `AGENT_CANON_SECRET_DIR`

## 3. 推奨

workspace、Docker state と build cache は Linux filesystem、Codex/SSH/GitHub CLI の
設定は Linux home に置きます。Git の利用者情報を設定し、SSH agent を選んだ場合だけ
現在の `SSH_AUTH_SOCK` を使います。機密素材の配置は下記の原則、VS Code の拡張は
`.vscode/extensions.json` に従います。

## 4. WSL2 Rule

WSL2 を主環境にできます。Docker Desktop 連携でも workspace は Linux 側に置き、
I/O・権限・symlink・大小文字の扱いが異なる Windows drive mount は正本運用に使いません。

## 5. Docker / Container Requirement

- `docker version` か `podman version` が通ること
- AgentCanon の公開 runtime image は `linux/amd64` と `linux/arm64` の OCI index から
  Docker が native variant を選択します。手動 `--platform` 指定や各PCでの build は
  AgentCanon 同期経路では行いません。
- Docker を使う場合、現在の shell から daemon socket に到達できること
- host で `make docker-build-check` を実行できることを推奨します
- default devcontainer は host `sudo`、system group、または runtime directory の
  事前作成を要求しません。GPU admission `gpu-admission` opt-in profile は
  repository-local `${repository_root}/.agent-canon/runtime` を user-owned primary
  UID/GID で作成し、container の `/var/lib/agent-canon/runtime` へ bind します。

補足:

- `docker` group にユーザーが入っていても、今の shell に group が反映されていない場合があります
- `getent group docker` に名前があっても `id` に `docker` が無ければ、新しい login shell を開きます

## 6. Dev Container / VS Code Requirement

VS Code の推奨拡張は `.vscode/extensions.json`。生成 Compose の既定は workspace
source-only です。[親 devcontainer の正本](../design/devcontainer/parent-devcontainer-policy.md)
が任意 profile、mount/forward、credentials、socket、secret、Git および欠落時の扱いを
定めます。既定起動はそれらの host state に依存せず、network は Compose 自動割当に任せます。

## 7. GPU Requirement

既定は CPU-only、GPU probe なし、`DEVCONTAINER_GPU_MODE=disabled`。GPU 実験で
`gpu-admission` を明示選択したときだけ
[GPU profile contract](../experiments/gpu-admission-r5-source-packet.md#devcontainer-gpu-admission-profile-composition)
を適用します。選択済みの GPU capability がなければ既定 profile へ降格しません。

## 8. Codex / Agent Requirement

- `codex` は host に入っていることを推奨します
- AgentCanon の Codex/tool runtime は source clone の `bootstrap.sh` が管理する共有非 root
  container で起動します。親の `.devcontainer` はこの runtime の installer/fallback ではありません
- container 内の Codex state は container-local です。認証に使う
  `OPENAI_API_KEY` と `OPENAI_BASE_URL` は runner の明示的な環境 forward で渡します。
- `gh` は host に入っていることを推奨します。AgentCanon tool container には GitHub 認証や
  host credentials を暗黙に渡しません。Issue/PR 操作は host workflow の責務です
- 初回 `gh auth login`、SSH key、GitHub host key 登録は host 側で行います。container
  から credentials または SSH を再利用する場合は、明示 optional profile を選択し、
  対象が存在するときだけ read-only mount または valid socket forward を使います。
- Docker socket と confidential secrets も既定では渡しません。必要な session だけ
  owner docs の `docker-host` または `host-secrets` profile を明示し、対象が無い場合は
  mount を省略します。
- AgentCanon source PR、eval archive、Issue/PR 操作を行う場合だけ、host から対象 GitHub remote へ到達できることを確認します。親は AgentCanon submodule を要求しません
- Linux / WSL の AgentCanon 自動同期は `agent-canon-sync.service` の one-shot 実行と
  `agent-canon-sync.timer` のみを使います。`scheduler enable` が systemd user manager
  を利用できない場合は `systemd_user_unavailable` を返し、手動の one-shot `sync` は継続して
  利用できます。
- confidential local Git remote を dev container から使う場合は、起動前に
  `AGENT_CANON_SECRET_DIR` と、書き込みが必要なときだけ
  `AGENT_CANON_SECRET_DIR_MODE=rw` を設定します。container 側 path は
  `AGENT_CANON_SECRET_MOUNT` で上書きできます。

## 9. 最低限の初期確認

```bash
uname -a
python3 --version
git --version
make --version
docker version
git status --short
make ci-quick
make docker-build-check
```

`gh auth status`、`ssh -T git@github.com`、secret directory、Docker socket、
`nvidia-smi` の確認は、対応する optional profile を明示選択した session だけで
行います。profile を選択しない既定確認は host file、credential、socket、GPU の
存在を要求しません。

WSL2 で Docker Desktop 連携を使う場合の追加確認:

```bash
grep -i microsoft /proc/version
docker context ls
```

## 10. 置き場の原則

- workspace は Linux filesystem 側に置く
- confidential local Git repo や secret material は repo tree に置かず、
  `AGENT_CANON_SECRET_DIR` で明示した host directory に置く
- `docker` state、Codex state、SSH key は Linux 側に置く。container への mount は
  owner docs の明示 optional profile に限定する
- template の canonical docs は host-global install を正本にしない

## Related

- [README.md](../README.md)
- Template-derived repositories may add root-local `QUICK_START.md` and `docker/README.md`.
- [server-host-contract.md](server-host-contract.md)
- [CONTAINER_OPERATIONS.md](../../CONTAINER_OPERATIONS.md)
- [parent-devcontainer-policy.md](../design/devcontainer/parent-devcontainer-policy.md)
- [TROUBLESHOOTING.md](../operations/TROUBLESHOOTING.md)
