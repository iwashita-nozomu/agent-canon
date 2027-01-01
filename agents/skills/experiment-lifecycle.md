# experiment-lifecycle
<!--
@dependency-start
contract skill
responsibility Owns experiment run identity, lifecycle state, reproducibility core, and explicit rerun/publication decisions without owning artifact files or report prose.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable experiment and report structure contract
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
@dependency-end
-->

## Method

既存結果で採否が決まれば、その根拠を使います。追加実験は依頼された測定や、判断を分ける観測に絞ります。長い実行では得られる情報と所要時間を比べます。

[設定](computational-optimization.md#hyperparameter-selection)と[手法の変更](computational-optimization.md#before-optional-changes)は分けて扱い、途中の結果から[残る実験](../internal-routines/experiment-change-loop.md)を見直します。

## Topic boundary

Use the project's execution entry point, topic layout and artifact records.

Follow [result retention](retention.md) when removing code or invalidating results.
For an experiment branch, record its origin, purpose and difference and complete
the [paper-level report](report-writing.md).
