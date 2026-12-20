<!--
@dependency-start
contract reference
responsibility Documents トラブルシューティング for this repository.
upstream design ../contracts/github-first-module-and-devcontainer-policy.md environment ownership boundary
@dependency-end
-->

# トラブルシューティング

よくある問題の入口だけを残します。詳細な手順は対応する正本を参照してください。

## チェックが通らない

- `make ci-quick` を再実行して、どの段階で落ちているかを切り分けます。
- Python 関連なら `pyproject.toml` の requested extras、現行 Python/pip、`pip check` の不整合を確認します。
- 文書関連なら `tools/bin/agent-canon docs check` を流します。
- 失敗したコマンド、いま残すべき保証、実際の観測を確認します。
  廃止が決まった挙動への検証は実装と一緒に除き、現行の保証が未確認ならそのまま報告します。
  [失敗時の判断](../runtime/runtime-profiles-and-check-matrix.md#validation-failure-response)を参照してください。

## Docker build が通らない

- `make docker-build-check` を実行して、build と container 起動のどちらで落ちるかを切り分けます。
- `docker` / `podman` がない環境では、GitHub Actions の `Docker Build` workflow を使います。
- repo-local `docker/Dockerfile`、`pyproject.toml`、AgentCanon shared image の責務境界に更新漏れがないか確認します。固定 OS/Python capability と Ubuntu 24.04 の Node/npm は一つの image に入り、追加ツールは typed manifest の owner です。
- Linux / WSL host の前提が怪しい場合は [documents/contracts/linux-wsl-host-requirements.md](../contracts/linux-wsl-host-requirements.md) を見ます。

## WSL / host 前提が怪しい

- repo が Linux filesystem 側にあるか確認します。
- `docker version` と `id` を見て、今の shell から daemon に到達できるか確認します。
- VS Code dev container が不安定なら `.devcontainer/` と [documents/contracts/linux-wsl-host-requirements.md](../contracts/linux-wsl-host-requirements.md) を見直します。

## import や依存が壊れる

- Python package dependency は `pyproject.toml` optional extras と、親が必要とする場合の image-build project-dependency lifecycle を正本にします。Docker image は固定 OS/Python capability、Ubuntu 24.04 apt の Node/npm、manifest-selected Agent/Codex tools、親 project dependencies を所有します。post-create は `image-verify` と container runtime readback だけを実行し、editable install、pip setup、network、package mutation、workspace repair を行いません。
- `image-verify` が receipt、manifest、plan、package、または executable の drift を `rebuild-required` と報告した場合は、post-create から install や repair を試さず、manifest/providerを反映した image を再buildします。
- `python/` 前提のスクリプトでは import path の前提を確認します。

## 実験が不安定

- partial run を正式結果として扱わないことを確認します。
- run 条件、出力先、比較条件を先に固定します。
- [agents/skills/experiment-lifecycle.md](../../agents/skills/experiment-lifecycle.md) と [agents/skills/research-workflow.md](../../agents/skills/research-workflow.md) を見直します。

## agent 運用が分からない

- [Workflow contract owners](../../agents/TASK_WORKFLOWS.md#workflow-contract-owners)
- [documents/codex/AGENTS_COORDINATION.md](../codex/AGENTS_COORDINATION.md)
- [agents/TASK_WORKFLOWS.md](../../agents/TASK_WORKFLOWS.md)
