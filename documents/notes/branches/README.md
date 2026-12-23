# Branch Notes
<!--
@dependency-start
contract reference
responsibility Documents Branch Notes for this repository.
upstream design ../README.md notes lifecycle index
@dependency-end
-->


`documents/notes/branches/` は、branch ごとの要約と関連 note への入口をまとめるディレクトリです。
このカテゴリは例外運用用です。通常運用では branch 名そのものではなく `main` 上の code、document、note を見ます。

## 役割

例外的に branch の目的、main への反映状況、必要な note・result への導線を残します。

## Format

原則 1 branch 1 file。topic を表す題名の下に branch 名、状態、主要知見、移行先を記載します。

## Retention Labels

- `persistent`: 継続利用または raw 結果の保管。
- `keep-while-active`: worktree や実験が有効な間に限り保持。
- `delete-ok`: 知見の移行が完了。削除操作は [Branch Scope](../../operations/BRANCH_SCOPE.md) に従います。

## Workflow

必要時に要約を作り、閉じる前に移行先、関連 note、final JSON の参照を更新します。

## Template

[BRANCH_NOTE_TEMPLATE.md](BRANCH_NOTE_TEMPLATE.md)
