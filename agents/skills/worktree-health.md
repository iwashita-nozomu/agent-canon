# worktree-health

<!--
@dependency-start
contract skill
responsibility Uses standard Git state to continue work and safely remove unused checkouts.
upstream design ../../documents/operations/BRANCH_SCOPE.md task scope and Git state preservation
upstream design ../../documents/operations/worktree-lifecycle.md checkout cleanup procedure
@dependency-end
-->

## 手順

対象 checkout の `git status --short --branch` と `git diff`、`git diff --cached` を確認し、配置・branch が論点なら `git worktree list --porcelain` と `git rev-parse --show-toplevel` を使います。自分の変更・利用者差分・進行中の merge を分け、共有 checkout の書込を順番にします。

競合は [integration](integration.md)、新規は [標準Git](../../documents/rule/repository-topic-clone.md)。不要になった checkout は commit・結果・ignored 内容の保存先と利用終了を確認し、[標準の片付け](../../documents/operations/worktree-lifecycle.md)を使います。

## 判断根拠

Git の branch・worktree・差分・merge の実状態を読み戻し、結果と保持理由を会話・Issueに残します。独自形式・marker・proof は要求しません。
