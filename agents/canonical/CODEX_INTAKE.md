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

依頼と追加指示を合わせ、[依頼全体から担当を選びます](../skills/agent-orchestration.md#decision-order)。影響を調べる範囲と、変更を許可された範囲を区別します。

## Optional Context

担当が判明していれば正本へ進みます。必要な箇所だけ参照します。

| 条件 | 正本 |
| --- | --- |
| 初見／外部仕様 | [入口と利用側](../skills/repository-reading.md)、[要求と例](../skills/long-form-writing.md#specification-input) |
| 原因、作業段階、実行入口 | [原因調査](../skills/dependency-analysis.md#method)、[作業段階](CODEX_WORKFLOW.md)、[実行経路](../skills/agent-orchestration.md#local-capability-priority) |
| Spec Kit／過去の知見 | [作業先](../skills/README.md#spec-kit)、[既存記録](../skills/agent-learning.md#reader-map) |

## Branch Reuse Default

同じ作業の branch・PR と保存すべき差分を再利用します。[ブランチ規約](../../documents/operations/BRANCH_SCOPE.md)と[標準Git](../../documents/rule/repository-topic-clone.md)に従います。

## ユーザー向け言語

進捗、報告、文書、引き継ぎは日本語で書き、コマンド、パス、識別子は原表記を保ちます。
