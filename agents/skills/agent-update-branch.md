# Agent Update Branch Skill
<!--
@dependency-start
contract skill
responsibility Documents Agent Update Branch Skill for this repository.
upstream design ../canonical/CODEX_WORKFLOW.md provides branch and closeout policy
upstream design ../../documents/operations/BRANCH_SCOPE.md commit/push authority and local-only state
upstream design ./agent-canon-update.md owns standalone AgentCanon source PRs
@dependency-end
-->

## Branch Reuse

[標準Git](repository-topic-clone.md)で互換な作業を再開します。非公開の feedback/knowledge は非公開記録、生成結果は [Eval](agent-eval-accumulation.md)、共有スキル・ツール・評価定義は [AgentCanonソース](agent-canon-update.md)へ。公開版の採用は [依存更新](dependency-module-change.md)、local merge は [統合](integration.md)、許可された公開は [PR処理](pr-processing.md)。
