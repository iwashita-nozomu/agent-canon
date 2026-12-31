# branch・worktree の片付け

<!--
@dependency-start
contract workflow
responsibility Removes unused Git checkouts while preserving work and results.
upstream design BRANCH_SCOPE.md branch scope and Git state preservation
upstream design ../rule/repository-topic-clone.md standard Git checkout operations
downstream design ../../agents/skills/git-workflow.md state and cleanup reader
@dependency-end
-->

この文書は cleanup 判断と legacy scope の扱いをまとめます。削除コマンドは
[標準 Git 手順](../rule/repository-topic-clone.md#クリーンアップ)に従います。

## cleanup 前の確認

対象 path、branch、利用者、保存すべき commit と結果を確認します。
[Git 状態の保全](BRANCH_SCOPE.md#git-状態の保全と整合性)に従い、利用中または所有不明の
checkout は残します。必要な成果と保存先を既存 Issue、PR、note から辿れる状態にします。

## 削除

利用終了と保存先を確認した exact checkout だけを削除します。worktree と branch は別々に
判断し、branch や remote ref の削除は対応する owner の操作として扱います。

## legacy scope の確認

古い `WORKTREE_SCOPE.md`、`scope_file`、action log は権限源にしません。現在の branch、HEAD、
差分、会話と照らして必要な知見だけ既存の設計、Issue、note に移します。

## 判断根拠

保存理由や未解決事項は既存の作業結果に記録します。cleanup 台帳や marker は追加しません。
