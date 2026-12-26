# Evidence and delivery

<!--
@dependency-start
contract agent-runtime
responsibility Owns detailed source-side Issue evidence, task continuation, reporting, and publication guidance.
upstream design ../../AGENTS.md conditional source reader map
upstream design ../../ROOT_AGENTS.md portable common boundaries
upstream design ../../documents/design/entrypoint-owner-map.md source and consumer split contract
upstream design ../internal-routines/verification-result-structuring.md verification findings and completion reporting
@dependency-end
-->

## Observed runtime failures

[Issue報告](../skills/issue-finding-report.md)で観測、確定原因、責務を分け、非公開情報は許可された元の保管先に留めます。

## Continuation and blockers

[完了条件](CODEX_COMPLETION.md#completion-readiness)まで進めます。行き詰まったら、最後に得た事実から前提と方法を見直し、別の手段を実行します。依存先の完了待ちには通知を使い、独立した作業を続けます。調査後も利用者の判断や権限が必要な点は、根拠と影響を添えて尋ねます。

## Result reporting

[検証結果と報告](../internal-routines/verification-result-structuring.md#structure-before-writeout)を正本とし、観測、判断に関係する失敗・未検証、成果物を結びます。

## Commit and push decisions

削除を含む実際の差分を合意範囲と照合し、[認められたブランチと宛先](../../documents/operations/BRANCH_SCOPE.md)だけへ反映します。利用者の変更と履歴を保持し、GitHub操作は [PR処理](../skills/pr-processing.md)。
