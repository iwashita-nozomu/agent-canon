# Git で作業用 checkout を扱う

<!--
@dependency-start
contract policy
responsibility Owns standard Git checkout creation, reuse, integration, and cleanup.
upstream design ../operations/BRANCH_SCOPE.md branch scope and preservation
downstream design ../../agents/skills/git-workflow.md checkout procedure
downstream design ../../agents/skills/dependency-module-change.md dependency checkout procedure
@dependency-end
-->

## 既存 checkout の再利用

対象 repository と branch を会話・Issue で特定し、`git status --short --branch`、
`git remote -v`、`git worktree list --porcelain` と `git diff` / `git diff --cached` で
実状態を読みます。該当する既存 checkout を再利用し、利用者の差分と commit を保持します。

## 作成

同じ repository には worktree を使います。

```bash
git worktree add -b <branch> <path> origin/<base>
git worktree add <path> <existing-branch>
```

別 repository は `git clone <url> <path>` の後に `git -C <path> switch -c <branch> origin/<base>`
で作成します。新しい branch は Issue 番号を含めます。Issue の閲覧・更新だけなら checkout は不要です。

## base 取込みと競合解消

作業開始時か PR 公開前に、実際の PR base を fetch して取り込みます。取得直後の同一 base から
始めた場合や Issue だけの作業では繰り返しません。必要な統合は
`git fetch origin <base>` と `git merge FETCH_HEAD` で行います。

競合時は `git status`、`git diff`、`git ls-files --unmerged` で双方の変更を読み、意図した
最終状態へ解消します。削除を復活させず、必要な変更は移行先へ反映します。index と作業中の
Git 操作を保持し、変更後は対象の diff と tree を確認します。

## 公開

合意済み scope だけを commit・push し、公開差分、branch、head を GitHub と Git で読み戻します。
push、PR 更新、local integration、remote merge は別操作です。詳細は
[PR 処理](../../agents/skills/pr-processing.md)に従います。

## クリーンアップ

保存すべき差分、commit、成果物を確認し、対象が他で使われていないことを確かめます。linked
worktree は `git worktree remove <path>`、独立 clone は確認した exact directory を削除します。
Git が削除を拒否した場合は保持して中身を確認します。削除後は path と
`git worktree list --porcelain` を読み戻します。branch の削除は checkout の回収と分けます。

## 判断根拠

Git の branch、worktree、index、merge state が正本です。独自 marker や receipt は要求しません。
