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

依頼と追加指示を合わせて、求められた成果と守る条件を把握します。
指定先から関連する実装・利用側・既存の成果までたどり、
[判断の順序](../skills/agent-orchestration.md#decision-order)に従って
作業を分ける必要性を判断します。調査で判明した依存先と、変更を許可された範囲を区別します。

## Optional Context
担当が判明している場合は、登録済みの入口から正本を直接読みます。

- 初見のリポジトリは[入口と継続中の作業](../skills/repo-onboarding.md)を確認します。
- 外部仕様は[要求と例の区別](../skills/long-form-writing.md#specification-input)を保ちます。
- 原因や参照先が曖昧なら[依存関係](../skills/dependency-analysis.md#method)を調べます。
- 作業経路は[ワークフロー](CODEX_WORKFLOW.md)、既存ツールと委譲先は
  [実行経路](../skills/agent-orchestration.md#local-capability-priority)で選びます。
- Spec Kit を使う場合は[作業先の確認](../skills/agent-orchestration.md#optional-spec-kit-feature-route)を参照します。
- 過去の知見が必要な場合は[既存の記録](../skills/agent-learning.md#reader-map)を利用します。

## Branch Reuse Default

同じ作業のブランチとPRを再利用し、保存すべき差分を確認します。
作成・再開・公開・削除は[ブランチ規約](../../documents/operations/BRANCH_SCOPE.md)と
[標準Gitの手順](../../documents/rule/repository-topic-clone.md)に従います。

## ユーザー向け言語

進捗、報告、文書、引き継ぎは日本語で書き、コマンド、パス、識別子は原表記を保ちます。
