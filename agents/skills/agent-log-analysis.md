# agent-log-analysis
<!--
@dependency-start
contract skill
responsibility Documents agent-log-analysis for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/runtime/runtime-log-archive.md accumulated eval and hook result storage
upstream design ../../documents/tools/search-coordination.md coordinated search policy
upstream design ../../documents/runtime/runtime-log-archive.md defines the external log archive mount
downstream design issue-finding-report.md converts compact log findings into durable issues
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs resolves the mounted log archive
downstream implementation ../../.codex/personal/skills/agent-log-analysis/SKILL.md exposes this workflow as a runtime skill
downstream design agent-eval-accumulation.md repairs missing accumulated eval family evidence
@dependency-end
-->

## Workflow

Fix outcome, period, revision and population. Compare intended behavior with observed action/results across affected routes; inspect original events when gaps, failures or conflicts could change the answer.

## Claims And Owner Boundaries

Explicit request: `selected_skills` with `skill_selection_kind=requested_skill`; inference: `candidate_skills`; observed use: `skills`. `skill_observation_status=unknown` or a mere mention is not evidence of execution.

Use [session counters](tokens.md) for cost. State any material coverage gaps.
For requested repairs, route the evidence to [runtime-log-repair](runtime-log-repair.md)
or [eval collection](agent-eval-accumulation.md).

## Optional learned step diagnosis

For a new learned analysis, use the [upstream OAT project](https://github.com/deeplearning-wisc/OAT) in its own environment with explicitly authorized, visible trace evidence. Do not recover hidden reasoning or access private session storage. Historical results remain at `eval-results/oat-step-diagnosis/diagnoses.jsonl`.

Record model, calibration and upstream revisions. A detection is a candidate, not a cause: check its locator against run evidence before routing a repair. Detection may return none; absent, unseen or truncated steps stay `unknown`, not normal. Dependent scores within a trajectory provide no formal false-positive guarantee. Diagnosis alone does not change code, Issue state or permissions.
