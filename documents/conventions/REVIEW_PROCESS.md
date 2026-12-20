<!--
@dependency-start
contract reference
responsibility Documents レビュー手順とポリシー for this repository.
upstream design README.md durable document index
upstream design ../runtime/private-feedback-knowledge.md GitHub Issue authority and private packet policy
upstream design ../runtime/runtime-profiles-and-check-matrix.json validation profile taxonomy owner
downstream design ../../agents/skills/change-review.md stable finding identity and focused recheck owner
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy
@dependency-end
-->

# レビュー手順とポリシー

この文書は、コード、文書、workflow、環境設定の変更を main-first 運用で安全に閉じるための review 手順を定めます。
現行の agent canon と skill canon に合わせて、必要な review family と実装判断を定めます。

## 適用範囲

選択した review は、コード・テスト・文書、必要な環境/workflow と研究完了判定を扱い、統合先は原則 main。

## 変更前に確認すること

合意 scope・acceptance・未確定点を先に固定し、変更する保証に必要なレビューと検証を選びます。

## Review Family の選び方

[change-review](../../agents/skills/change-review.md) を起点に、独立判断が必要な言語・設計・文書・研究の owner だけを選びます。C++ は [project build](../design/cpp-build-layout.md) の正規入口。

## Decision ownership and selected reruns

判断と根拠を対象箇所に結び、修正後は前回 finding ID/disposition と無効になった根拠だけを [再確認](../../agents/skills/change-review.md#review-and-recheck)。合意した scope・結果変更はユーザーが判断します。

## 実行チェック

[検証の指針](../../agents/canonical/CODEX_COMPLETION.md#6-validation) と対象契約で選択。文書は [md-style-check](../../agents/skills/md-style-check.md) と本文の意味を確認します。

## Review Flow

最終差分を要求・保証・削除後の参照と照合。数式・仕様は [実装境界](../design/algorithm-implementation-boundary.md)、失敗や未実行は [テスト責務](coding-conventions-testing.md#3-unit-test-contract) により前提/入力/実装/oracle を分離します。

## マージ条件

統合差分で合意結果と必要な検証/レビューを確認し、[PR](../../agents/skills/pr-processing.md#base-integration-and-merge-readiness)・[branch](../operations/BRANCH_SCOPE.md) の既存経路で公開。

## エビデンス保存

再利用する長文・全体分析は `reports/`、補助知見は `documents/notes/`、実験/Eval/hook/ユーザー向け結果は各 owner。通常の review context は会話と Git/PR で追います。

## Findings の扱い

- `fix now` は、合意した成果を損なう回帰、矛盾、検証不足です。影響した根拠を確認します。
- `follow-up` は、今回の受け入れ範囲とは独立して扱う課題です。
- `delete-ok` は、用途を確認した結果、削除できる旧経路や重複資産です。

## Review Finding Issue Routing

現差分で閉じる finding は選択レビューへ。後続の durable defect は repository-qualified GitHub Issue のみを正本とします。offline は private `agent-canon-log/feedback/issue-packets/pending/` に locator/digest のみ保存。`agent-canon issue-sync --sync-pending --repo <owner>/<repo>` を Host が指定 repo にだけ実行し、URL/number/title/body/state の照合なし・再送不明時は解決せず、別 repo の保留も残します。

## 関連正本

- [agents/TASK_WORKFLOWS.md](../../agents/TASK_WORKFLOWS.md)
- [agents/canonical/ARTIFACT_PLACEMENT.md](../../agents/canonical/ARTIFACT_PLACEMENT.md)
- [agents/skills/README.md](../../agents/skills/README.md)
- [agents/workflows/workflow-references.md](../../agents/workflows/workflow-references.md)
