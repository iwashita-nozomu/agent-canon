# Gitで作業用checkoutを扱う

<!--
@dependency-start
contract policy
responsibility Owns standard Git checkout creation, reuse, main integration, and cleanup.
upstream design ../operations/BRANCH_SCOPE.md branch scope and preservation
downstream design ../../agents/skills/repository-topic-clone.md checkout procedure
downstream design ../../agents/skills/dependency-module-change.md dependency checkout procedure
@dependency-end
-->

## 既存checkoutの再利用

対象と branch を会話・Issue で確認し、`git status --short --branch`、
`git remote -v`、`git worktree list --porcelain`、`git diff` と `git diff --cached` で実状態を読みます。
既存の該当 checkout を再利用し、利用者の差分・未公開 commit・ファイルを保持します。

## 作成

同じリポジトリは `git worktree add -b <branch> <path> origin/<base>`、
既存 branch なら `git worktree add <path> <branch>` を使用します。Git が使用中と示したら、
その実 path を確認して再利用します。別リポジトリは `git clone <url> <path>` の後
`git -C <path> switch -c <branch> origin/<base>`。新規配置の目安は
`workspace/<topic>/<repo>`、branch は Issue 番号を含めます。
Issue だけの読み取り・更新に checkout、branch、main 同期は不要です。

## base取込みと競合解消

作業開始時か PR 公開前に、実際の PR base を fetch・merge します。
新規 branch を取得直後の同じ commit から始めた場合は繰り返しません。公開時に最新 base が
必要なら remote を読み戻します。stacked PR や Issue だけの作業に不要な main 同期を加えません。

競合は `git status`、`git diff`、`git ls-files --unmerged` で双方を確認し、
`git add` / `git rm` と `git merge --continue` で解消します。移動・削除は
`git diff` と `git ls-tree` で確認し、意図した削除と競合した必要な変更は移行先へ。
利用者の差分と作業中の Git 操作は保持します。

## 公開

依頼範囲だけ commit・push し、[pr-processing](../../agents/skills/pr-processing.md)
に従って公開を確認します。push、PR・Issue 更新、local integration、remote merge は別の操作。
実 branch、HEAD、公開差分を読み戻し、既存の記録に残します。

## クリーンアップ

変更・成果物（ignored、submodule 内も必要に応じて）を保存し、他で未使用と確認します。
linked worktree は `git worktree remove <path>`、独立 clone は確認した exact directory のみ削除。
Git が拒否したら実状態を調べ、未知のファイルを保持します。削除後は path と
`git worktree list` を確認し、branch 削除は local/remote ごとに保存・使用状況を確認します。

## 判断根拠

Git を branch・worktree・index・merge 状態の正本とします。独自 marker や receipt は
要求せず、範囲・公開判断を会話・Issue・PR に記録します。
