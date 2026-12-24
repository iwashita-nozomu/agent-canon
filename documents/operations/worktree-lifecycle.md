# branch・worktreeの片付け

<!--
@dependency-start
contract workflow
responsibility Removes unused Git checkouts while preserving work, results, and user data.
upstream design BRANCH_SCOPE.md branch scope and Git state preservation
upstream design ../rule/repository-topic-clone.md standard Git checkout operations
downstream design ../../agents/skills/worktree-health.md state and cleanup reader
@dependency-end
-->

## cleanup前の確認

確認するのは exact path、branch、現利用者、処理、保存すべき commit/結果です。[Git 状態の保全](BRANCH_SCOPE.md#git-状態の保全と整合性) を使い、必要なら ignored 成果物と submodule の差分/local commit も見ます。実験の原稿、結果、起点と目的を辿れることを確認。squash/rebase は PR・`git diff`・`git cherry` で保存先を照合します。利用中または所有不明なら保持し、独立作業は続けます。

## 削除

保存と利用終了を確認し、linked worktree は `git worktree remove <path>`、独立 clone は確認した exact directory を削除します。Git が拒否した場合は実内容を確認。削除後は path と `git worktree list --porcelain` を読戻します。branch は別途保存先を確認して `git branch -d <branch>`。remote branch の削除は別の公開操作です。

## legacy scope の確認

古い `WORKTREE_SCOPE.md`/note は判断に必要な場合だけ現 branch・HEAD・差分・会話と照らします。残す知見を既存文書/Issue へ移し、利用終了した exact path だけを片付けます。

## 判断根拠

保持物、削除 path、未解決の保持理由は既存の作業結果にまとめ、cleanup 台帳や marker を追加しません。
