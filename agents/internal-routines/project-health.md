# project-health
<!--
@dependency-start
contract agent-runtime
responsibility Documents project-health for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

定期的に CI/CD、文書、ランタイム、環境のずれを観測します。

## Use When

日次・週次・継続運用では [対象領域](#monitoring-areas) を確認します。

## Core References

- [documents/runtime/runtime-profiles-and-check-matrix.md](../../documents/runtime/runtime-profiles-and-check-matrix.md)
- [documents/conventions/REVIEW_PROCESS.md](../../documents/conventions/REVIEW_PROCESS.md)
- [agents/internal-routines/project-review.md](project-review.md)

## Expected Outcome

`fix now`、`follow-up`、`watch` に分け、局所修正か全体レビューかを示します。

## Monitoring Areas

実行環境とスキル配布、CI/CD の品質、Docker と依存、文書・業務手順の参照、残った作業ツリー・ブランチ・ノート。

## Selection

観測された変更やずれを [検証プロファイル](../../documents/runtime/runtime-profiles-and-check-matrix.md) で分類し、該当経路だけを使います。変更がないことを理由に共通チェックを一律実行しません。

## Boundary

差分は [change-review](../skills/change-review.md)。全体の兆候があるときだけ [project-review](project-review.md) に進みます。
