# agent-log-analysis
<!--
@dependency-start
contract skill
responsibility Diagnoses agent behavior and traces requested repairs to the responsible operation.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/runtime/runtime-log-archive.md accumulated eval and hook result storage
upstream design ../../documents/tools/search-coordination.md coordinated search policy
downstream design issue-finding-report.md converts compact log findings into durable issues
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs resolves the mounted log archive
downstream implementation ../../.codex/personal/skills/agent-log-analysis/SKILL.md exposes this workflow as a runtime skill
downstream design agent-eval-accumulation.md repairs missing accumulated eval family evidence
@dependency-end
-->

## Workflow

Identify the requested outcome, period, source revision and population.
Start with existing summaries and inspect original events where gaps,
failures or conflicting observations could change the answer. Compare the
intended behavior with actions and results across all affected routes.

## Claims And Owner Boundaries

`selected_skills` with `skill_selection_kind=requested_skill` represents
explicit requests. `candidate_skills` records inferred candidates and `skills`
records observed use. With `skill_observation_status=unknown`, execution
remains unobserved. A mention alone establishes none of these.

Compare [behavior under the same conditions](empirical-prompt-tuning.md#workflow)
and use [session counters](tokens.md) for cost. For archived invocations,
use the [selected event trace](../../documents/tools/agent-canon.md#agent-loop-trace-export).
State material coverage gaps.

## Requested repairs

Trace the original event to [selection](task-routing.md),
[collection](agent-eval-accumulation.md) or
[delivery](../../documents/runtime/runtime-log-archive.md). Fix the shared
cause once and recheck the result, event and attribution at the original entry point.

## Optional learned step diagnosis

Use [OAT](https://github.com/deeplearning-wisc/OAT) in its own environment
with authorized, visible traces. Protect private sessions and hidden reasoning.
Historical results live in `eval-results/oat-step-diagnosis/diagnoses.jsonl`.

Keep model, calibration and upstream revisions. Check selected steps against
the underlying run before attributing a cause. Missing or truncated evidence
stays `unknown`. Scores within a trajectory are dependent, which limits
false-positive claims. Any action follows the original authorization.
