# Codex Intake

<!--
@dependency-start
contract agent-runtime
responsibility Owns task intake, checkout continuity, bounded context reading, and repository boundaries.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../skills/long-form-writing.md specification input classification and meaning preservation
@dependency-end
-->

## 1. Intake

依頼と追加指示から成果・条件を揃え、指定先から実装・利用側・既存結果をたどります。[判断の順序](../skills/agent-orchestration.md#decision-order)で分担を決め、見つかった依存と変更権限を区別します。

## Optional Context

担当が判明していれば正本へ進みます。必要な箇所だけ参照します。

| 条件 | 正本 |
| --- | --- |
| 初見／外部仕様 | [入口と保留中の作業](../skills/repo-onboarding.md)、[要求と例](../skills/long-form-writing.md#specification-input) |
| 原因、作業段階、実行入口 | [原因調査](../skills/dependency-analysis.md#method)、[作業段階](CODEX_WORKFLOW.md)、[実行経路](../skills/agent-orchestration.md#local-capability-priority) |
| Spec Kit／過去の知見 | [作業先](../skills/agent-orchestration.md#optional-spec-kit-feature-route)、[既存記録](../skills/agent-learning.md#reader-map) |

## Branch Reuse Default

同じ作業の branch・PR と保存すべき差分を再利用します。[ブランチ規約](../../documents/operations/BRANCH_SCOPE.md)と[標準Git](../../documents/rule/repository-topic-clone.md)に従います。

## ユーザー向け言語

進捗、報告、文書、引き継ぎは日本語で書き、コマンド、パス、識別子は原表記を保ちます。
