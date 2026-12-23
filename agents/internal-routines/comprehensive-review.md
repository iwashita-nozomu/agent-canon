# comprehensive-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents comprehensive-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

`project-review` が選んだ全体レビューを既存の検証プロファイルで裏づけます。

## Use When

文書・スキル・ツールや統合設定を横断する確認が必要な場合。

## Core References

- [documents/runtime/runtime-profiles-and-check-matrix.md](../../documents/runtime/runtime-profiles-and-check-matrix.md)
- [agents/internal-routines/project-review.md](project-review.md)

## Expected Outcome

各チェックの状態と再現できる失敗を示し、局所修正と全体整理を分けます。

## Selection

[project-review](project-review.md#review-scope) の対象から [検証プロファイル](../../documents/runtime/runtime-profiles-and-check-matrix.md) を選びます。独自のコマンドや、プロファイル外の検査は追加しません。

## Boundary

局所差分は [change-review](../skills/change-review.md)、研究は [research-perspective-review](research-perspective-review.md)。
