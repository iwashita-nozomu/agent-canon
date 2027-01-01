<!--
@dependency-start
contract reference
responsibility Defines retention and visualization rules for result logs and reports.
upstream design ../conventions/coding-conventions-logging.md defines JSONL logging conventions
downstream design experiment-report-style.md defines human-readable experiment reports
@dependency-end
-->

# Result Log Retention And Visualization

## Storage Classes

An experiment run belongs to a topic, variant and run name. The run directory is
`experiments/<topic>/result/<run-id>/`. Its `raw/` directory holds working data,
`summary/` holds compact records and snapshots, and `logs/` holds diagnostic logs.
The [reader-facing report](experiment-report-style.md) lives at
`experiments/<topic>/report/<run-id>.md` or the project's existing report location, not both.

`agent-canon update-latest-result experiments/<topic>/result --variant <variant>`
publishes the variant's `LATEST.<variant>.json` and `LATEST.<variant>.md` together.
The lock and generation check protect newer results. A failed second replacement
restores the first file.

[Runtime logs](../runtime/runtime-log-archive.md) use the external archive.
Review and test scratch output belongs in the configured runtime.

## Visualization Rules

The topic's `visualization.py` reads the recorded run and publishes its
[figures](../../agents/skills/result-visualize.md#chart-families) beside the summary.
Keep the inputs needed to reproduce a figure, such as source edges for a graph.
See [HTML access](../tools/html_artifact_access.md) for remote viewing.

## Retention Rules

Keep reports, compact results, figures and archive references in Git.
Raw research data, logs and checkpoints belong in approved external storage.
Clean up task-specific scratch files after use, preserving evidence for the reported result.

### Withdraw experiment code and results

A run is tied to the code at its recorded commit. Withdraw its results with that code.
On finding a mathematical error in the experiment scope, comparison or implementation,
trace it to the affected runs and remove their outputs and archive copies at discovery.
Rebuild mixed aggregates, plots and claims from valid runs. Update both latest pointers
or remove the pair when it points to a withdrawn run.

Record the cause and affected runs in the existing report or Issue. Keep valid unfavorable results.

## Experiment Archive And Summary Retention

Preserve the execution commit and the inputs needed to reproduce a retained run.
The [annex archive](../operations/annex.md) at
`experiments/<topic>/raw/<variant>/<run-id>.tar.gz` holds the raw files and a manifest
linking them to the recorded summary and run manifest. Git tracks its annex reference.
Confirm the payload is retrievable at the configured destination.

The [experiment branch](../operations/BRANCH_SCOPE.md#experiment-topic-branch-scope)
makes the adopted results, source revision and archive retrieval method accessible from the existing report on `main`.
