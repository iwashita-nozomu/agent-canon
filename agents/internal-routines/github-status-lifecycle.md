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

設定済みの GitHub transport を直接使います。例えば `gh issue view <number> --repo <owner/name> --json number,url,state,labels,comments` で現在の状態、`gh label list --repo <owner/name>` で必要ラベルを確認します。根拠は同じ Issue の既存 comment を照合するか、許可された `gh issue comment` で追加し、返された comment の内容・Issue identity を読み戻します。未確認の対象・試した方法・必要条件も記録します。

直前状態の managed labels と必要ラベルの差分だけを `gh issue edit --add-label/--remove-label` または対応する connector 操作で反映します。legacy aliases も対象とし、管理外ラベルは変更しません。同じ Issue を読み戻して必要ラベルと他ラベル、根拠 comment が維持されたことを確認します。応答途絶・競合・不一致では再読し、未反映の許可済み差分だけを判断します。無断 rollback や comment 二重送信は行いません。新規 Issue の公開 receipt は既存の issue-sync staging を使います。
