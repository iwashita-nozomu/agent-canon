# research-perspective-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents research-perspective-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

研究変更や実験証拠を独立した観点から確認します。

## Use When

比較設計、ベンチマーク、成果物、報告方針を大きく変えるときや、採否判断の前。

## Review perspectives

依頼と結果から判断を変えうる独立観点だけを選び、同じ根拠を確認する観点はまとめます。

## Perspective To Subagent Mapping

- `reproducibility` -> `reproducibility_reviewer`
- `scientific-computing` -> `scientific_computing_reviewer`
- `benchmark` -> `benchmark_reviewer`
- `artifact` -> `artifact_reviewer`
- `fair-data` -> `fair_data_reviewer`
- `ml-science-reporting` -> `ml_science_reviewer`

## Outputs

観点ごとに findings と follow-up を先に示し、`fix now`、`follow-up`、`delete-ok` に分けます。
