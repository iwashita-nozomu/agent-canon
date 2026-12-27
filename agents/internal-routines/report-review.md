# report-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents report-review for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../skills/report-writing.md evidence figure owner
@dependency-end
-->


## Purpose

`experiments/<topic>/report/<run-id>.md` の読みやすさと証拠を確認します。`agentcanon.experiment-run-identity/v2` の topic/run_name と manifest の variant を照合し、同名 run や旧 topic-only path を混ぜません。

## Use When

実験報告を新規作成したとき、要約・結論を更新したとき、終了判断の前。

## Core References

- [documents/experiments/experiment-report-style.md](../../documents/experiments/experiment-report-style.md)
- [documents/experiments/experiment-critical-review.md](../../documents/experiments/experiment-critical-review.md)
- [templates/agents/experiment_report.md](../../templates/agents/experiment_report.md)

## Review criteria

結論を対応する実験に照らし、比較対象・指標・仮定・検証範囲と、参照した実行条件を確認します。[必要な根拠図](../skills/report-writing.md#evidence-figures)が実ファイルとして該当主張に対応していることも確認します。

## Decision States

[既存の判断状態](experiment-change-loop.md#decision-states)を再利用します。構成・表現だけなら文章を修正し、解析・比較が不足なら追加検証、protocol や実行が不適切なら再実行します。

## Boundary

比較の妥当性は [critical-review](critical-review.md)。実行は [experiment-lifecycle](../skills/experiment-lifecycle.md)、反復は [experiment-change-loop](experiment-change-loop.md)。
