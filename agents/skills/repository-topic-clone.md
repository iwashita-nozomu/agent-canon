# repository-topic-clone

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

[標準Gitの正本](../../documents/rule/repository-topic-clone.md)から必要な操作だけ選びます。Issue-only の読込・更新に checkout は不要です。

source branch が必要なら [Gitの実状態](worktree-health.md#手順)を確認し、同じ作業場所と利用者差分を再利用します。新規の場合は `git worktree add` または `git clone` を使い、branch 名に Issue 番号、取込先には実際の PR base を使用します。stacked PR でも指定先を使います。

変更・削除後に検証し、共有・公開・統合・Issue更新は選択された操作だけ行います。終了時は保存先を確認して [標準の片付け](../../documents/operations/worktree-lifecycle.md) を使います。依存は [dependency-module-change](dependency-module-change.md)、競合は [integration](integration.md)、GitHub 公開は [pr-processing](pr-processing.md)。

## この手順を使う理由

Git の実状態で再開・統合・片付けを判断し、専用コマンドや形式チェックを増やしません。
