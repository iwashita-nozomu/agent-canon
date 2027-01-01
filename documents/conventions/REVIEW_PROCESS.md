<!--
@dependency-start
contract reference
responsibility Documents レビュー手順とポリシー for this repository.
upstream design README.md durable document index
upstream design ../runtime/private-feedback-knowledge.md GitHub Issue authority and private packet policy
upstream design ../runtime/runtime-profiles-and-check-matrix.md validation profile taxonomy owner
downstream design ../../agents/skills/change-review.md stable finding identity and focused recheck owner
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy
@dependency-end
-->

# レビュー手順とポリシー

[変更レビュー](../../agents/skills/change-review.md)では、依頼された版とその利用側から、実際に起きる問題と影響を示します。
[数式から実装への対応](../design/algorithm-implementation-boundary.md)や[テストの前提](coding-conventions-testing.md#3-unit-test-contract)に問題があれば、食い違いが生じる箇所を指します。

## 所見の残し方

判断の経緯は会話や PR に残します。独立したレビュー文書を依頼された場合は `reviews/` に対象の版と所見を記し、
過去の版は Git の履歴からたどります。後続の不具合は[対象リポジトリの Issue](../runtime/private-feedback-knowledge.md) で扱います。

修正後は影響する所見を[再確認](../../agents/skills/change-review.md#review-and-recheck)します。
統合には [PR の運用](../../agents/skills/pr-processing.md#base-integration-and-merge-readiness)を使います。
