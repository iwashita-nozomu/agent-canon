# experiment-change-loop
<!--
@dependency-start
contract agent-runtime
responsibility Documents experiment-change-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

結果から採用・追加検証・手法変更を判断します。

## Canonical Loop

問い・対照・条件を揃え、必要な変更と根拠を選びます。作用を切り分ける場合は変更を分けます。差・欠落には仮定を再確認し、既存結果の解析、追加検証、再実行を選びます。実行・保存は [experiment-lifecycle](../skills/experiment-lifecycle.md)。

## Decision States

- `report_rewrite_required`: 既存証拠で説明を修正。
- `extra_validation_required`: 結論の不足証拠を補う。
- `rerun_required`: 実装・比較条件を修正し新しい run。
- `approved`: 合意した結果を証拠が支持。

比較根拠と判断は既存報告に記録。必要なら [実験変更](../../templates/agents/experiment_change_loop.md)、[実行](../../templates/agents/experiment_log.md)、[判断](../../templates/agents/decision_log.md) の雛形を選びます。
