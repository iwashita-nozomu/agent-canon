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

失敗した command、観測事実、残す保証を確認し、[検証の正本](../runtime/runtime-profiles-and-check-matrix.md#validation-failure-response) を使います。Python では selected extras、Python/pip と `pip check` を確認。文書は変更種別に合う検証を選びます。

## Docker build が通らない

build と起動を分け、[コンテナの owner 境界](../../CONTAINER_OPERATIONS.md#operating-boundary) を確認します。ローカル環境に runner がない場合は既存の GitHub workflow を確認します。

## WSL / host 前提が怪しい

対象 repo の Linux filesystem、失敗した shell からの Docker 到達性・実行 identity、dev container 設定を [Linux/WSL 要件](../contracts/linux-wsl-host-requirements.md) と照合します。通常の bootstrap へ再検査を追加しません。

## import や依存が壊れる

Python extras、repo の import path と image build の依存宣言を確認します。`image-verify` が `rebuild-required` を返したら owner の manifest/provider を使い image を rebuild します。post-create は verify/readback であり、pip、editable setup、network、修復を行いません。

## 実験が不安定

比較条件・run 条件・出力先を固定し、partial run と正式結果を区別します。[実験手順](../../agents/skills/experiment-lifecycle.md) と [研究手順](../../agents/skills/research-workflow.md) を使います。

## agent 運用が分からない

[Workflow owners](../../agents/TASK_WORKFLOWS.md#workflow-contract-owners) または [Agent coordination](../codex/AGENTS_COORDINATION.md) を選びます。
