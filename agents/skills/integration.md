# integration
<!--
@dependency-start
contract skill
responsibility Integrates a prepared local branch into its selected base and closes conflict/tree readback.
upstream design ../canonical/CODEX_WORKFLOW.md authorized branch and commit lifecycle
upstream design ../../documents/operations/BRANCH_SCOPE.md commit correctness and integration scope
upstream design ./worktree-health.md checkout health and cleanup readback
upstream design ./pr-processing.md GitHub Issue/PR publication boundary
downstream implementation ../../.codex/personal/skills/integration/SKILL.md runtime discovery shim
@dependency-end
-->

## Route

確認するのは source・base・[checkout 状態](worktree-health.md)・承認・差分と検証。規定の Git merge で提供側から統合します。

競合では両側の意図、利用側、ユーザー差分を照合します。必要な挙動は置換先へ移し、意図した削除を `git rm` で保ちます。契約が両立しない場合は確認します。

統合後の追加・削除・改名・リンク・ファイル種別を比較し、競合解消で変わった挙動と相互作用を検証します。公開は [PR 処理](pr-processing.md)。
