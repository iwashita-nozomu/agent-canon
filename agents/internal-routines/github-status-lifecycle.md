# GitHub status lifecycle

<!--
@dependency-start
contract agent-runtime
responsibility Defines Issue status-label reconciliation using ordinary evidence comments and native GitHub identities.
upstream design ../../documents/conventions/software-engineering-principles.md correctness, ownership, failure, and traceability
upstream design ../../documents/operations/issue-label-taxonomy.toml repository label mapping
downstream design ../skills/pr-processing.md invokes this routine inside the publication boundary
downstream implementation ../../.codex/personal/skills/_github-status-lifecycle/SKILL.md private runtime adapter
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/github_status_lifecycle.rs transport and reconciliation
@dependency-end
-->

## Status and evidence

対象リポジトリで許可された状態変更は `github-status-lifecycle` に委ねます。
`[status_lifecycle]` で定義したラベルと `legacy_aliases` を管理対象とし、
利用者が付けた他のラベルを保ちます。

| 状態 | 根拠 | ラベル |
| --- | --- | --- |
| active | 実装中または修正が必要 | `active` |
| review-ready | 引き継ぎ可能で必要な確認が完了 | `ready_for_review` |
| review-ready-unverified | 引き継ぎ可能だが外部条件で必要な確認が残る | `ready_for_review` と `needs_verification` |

対象のIssue、修正内容、判断根拠、結果、ブランチやPRへのリンクを照合します。
外部条件で確認を保留した場合は対象の性質、試した方法と必要な条件を明記します。
更新前にリモートの現状を確認し、差分だけを反映して同じIssueを読み戻します。
失敗時は実際の状態から再開します。
