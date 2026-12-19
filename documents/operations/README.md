<!--
@dependency-start
contract reference
responsibility 日常作業、branch、PR、worktree、検証、troubleshooting、legacy cleanup の文書入口。
upstream design ../README.md documents 索引と正本境界。
@dependency-end
-->

# 作業運用

この directory は、設計そのものではなく、作業を開始・進行・終了するときの運用を
扱います。作業対象の責務や実装境界は `../design/` または該当する契約文書を参照します。

## 構成

- [BRANCH_SCOPE.md](BRANCH_SCOPE.md): branch と Git の作業境界。
- [annex.md](annex.md): Git の pointer/metadata と git-annex payload の操作境界。
- 検証は [選択した変更契約](../../agents/canonical/CODEX_COMPLETION.md#6-validation)、開発環境は [環境の所有者](../../CONTAINER_OPERATIONS.md)、公開は [commit・pushの判断](../../agents/canonical/ROOT_DELIVERY.md#commit-and-push-decisions) に従う。
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md): 障害対応の入口。
- [worktree-lifecycle.md](worktree-lifecycle.md): 古い worktree・scope・action log のcleanup。
- [notes-lifecycle.md](notes-lifecycle.md): notes の lifecycle。
- [issue-label-taxonomy.md](issue-label-taxonomy.md): Issue の分類。

運用文書は、実装・設計の正本を複製せず、参照先と完了条件を示します。
