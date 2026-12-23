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

権限のある変更だけを `github-status-lifecycle` に委ねます。`[status_lifecycle]` と `legacy_aliases` だけを管理し、他ラベルを保持します。

- 実装中・要修正 → `active`
- 引継ぎ可能・確認完了 → `ready_for_review`
- 引継ぎ可能・外部条件で未確認 → `ready_for_review` と `needs_verification`

Issue、修正、根拠、結果、branch/PR を照合。未確認なら対象・試した方法・必要条件を記録します。更新前に remote を読み、差分だけ適用して同じ Issue を読み戻し、失敗時は実状態から再開します。
