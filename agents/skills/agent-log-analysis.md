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
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_runtime_dashboard.rs owns the on-demand improvement guide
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

Use [session counters](tokens.md) for cost. State any material coverage gaps.
For requested repairs, route the evidence to [runtime-log-repair](runtime-log-repair.md)
or [eval collection](agent-eval-accumulation.md).

## Optional learned step diagnosis

When OAT diagnosis was explicitly selected, read its records from the external runtime artifact at
`eval-results/oat-step-diagnosis/diagnoses.jsonl`. It is a local, offline producer over the caller's
explicit trace bundle; it does not discover sessions or collect logs. Its input
contains the question, visible tool-event summaries, visible assistant output,
and rubric outcome references. Hidden reasoning and private session storage are
not inputs.

Preserve the model, calibration, and upstream revisions with each selected
step. A selected step is an investigation candidate, not an established cause;
trace its evidence locator and compare it with the underlying run evidence
before routing a repair. Detection mode may return no selected steps. Missing,
unobservable, or truncated steps stay `unknown` and do not count as normal.
The calibrated step scores are dependent within a trajectory, so the artifact
does not claim a formal false-positive guarantee. A diagnostic record alone
does not trigger code changes, Issue closure, or permission changes.
