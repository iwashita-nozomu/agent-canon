# git-workflow

<!--
@dependency-start
contract workflow
responsibility Uses standard Git to create, reuse, integrate, and remove task checkouts.
upstream design ../../documents/rule/repository-topic-clone.md standard Git procedure
upstream design ../../documents/operations/BRANCH_SCOPE.md branch scope and preservation
downstream implementation ./catalog.yaml public skill discovery
@dependency-end
-->

## 手順

Issue の読込・更新は [GitHub](pr-processing.md) で行います。ソースを扱う場合は[標準 Git](../../documents/rule/repository-topic-clone.md) を使います。

`git status --short --branch`、`git diff`、`git diff --cached` から自分の変更、利用者の差分、進行中の操作を区別します。作業場所の特定には `git worktree list --porcelain` と `git rev-parse --show-toplevel` を使います。

同じ目的の作業場所を再利用し、共有 checkout への書き込みは順番に行います。新規は `git worktree add` または `git clone` を使い、branch 名に Issue 番号を含めます。依存更新は [dependency-module-change](dependency-module-change.md) に従います。

## 統合

対象の source、実際の PR base、権限と差分を確かめ、依存の提供側から統合します。競合では両側の意図と利用側を照合し、必要な変更を移行先に反映します。意図した削除は `git rm` で保ち、契約が両立しない場合は確認します。

統合後の追加、削除、改名、リンクとファイル種別を照合し、競合解消で変わった挙動と相互作用を確かめます。[GitHub への公開](pr-processing.md)は合意した範囲で行います。

## 片付け

利用終了と commit、結果、ignored ファイルの保存先を確認して、[対象の checkout を片付けます](../../documents/operations/worktree-lifecycle.md)。操作後に Git で対象と残す作業を確認します。
