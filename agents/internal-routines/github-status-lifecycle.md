# GitHub status lifecycle

<!--
@dependency-start
contract agent-runtime
responsibility Defines Issue status-label reconciliation using ordinary evidence comments and native GitHub identities.
upstream design ../../documents/conventions/software-engineering-principles.md correctness, ownership, failure, and traceability
upstream design ../../documents/operations/issue-label-taxonomy.toml repository label mapping
downstream design ../skills/pr-processing.md invokes this routine inside the publication boundary
@dependency-end
-->

## Status and evidence

対象 Issue の repo/number、着手・引継ぎ・検証結果を確認し、[taxonomy](../../documents/operations/issue-label-taxonomy.toml) の managed labels だけを変更します。

- 実装中・要修正 → `active`
- 引継ぎ可能・確認完了 → `ready_for_review`
- 引継ぎ可能・外部条件で未確認 → `ready_for_review` と `needs_verification`

既存の根拠を再利用し、[Issue上の結果](github-connected-work.md#use-and-boundary)を読み戻します。他のラベルは保持します。
