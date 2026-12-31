# Topic-first experiment report title

<!--
@dependency-start
contract template
responsibility Provides a reader-facing report for one experiment run.
upstream design ../../documents/experiments/experiment-report-style.md report structure and evidence
upstream design ../../documents/experiments/experiment-critical-review.md conclusion review
upstream design ../../agents/skills/report-writing.md report preparation
@dependency-end
-->

- Run ID: {{RUN_ID}}
- Task: {{TASK}}
- Owner: {{OWNER}}

## Abstract

Write last. State the question, method, main result, conclusion, and limitation.

## Question and context

Describe the question, formulation, assumptions, relevant prior work, comparison target, and metrics.

## Protocol

Record the command, source revision, environment, input range, and comparison conditions needed to interpret the run.

## Results

Report observations with relevant quantities, variation, failures, and links to result artifacts and figures.

## Discussion and limitations

Explain what the evidence supports, alternative interpretations, and what remains untested.

## Reproducibility and artifacts

Link the source revision, command, environment, input/configuration, and retained summaries and figures. Apply the [result-retention policy](../../documents/experiments/result-log-retention-and-visualization.md#retention-rules) to raw outputs.

## AI assistance, if used

Describe its contribution and the human verification and decisions that matter to the result.

## Critical review and carry-over

When relevant, record overclaim risks, missing evidence, and justified next work.
