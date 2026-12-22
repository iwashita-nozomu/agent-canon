# Evaluate Agent Run

`agent-canon run-evaluation` scores one run bundle and optionally writes its
`agent_evaluation.md` report through the external runtime artifact boundary.

## Command

```text
tools/bin/agent-canon run-evaluation (--run-id <run-id> | --report-dir <path>)
  [--report-root <path>] [--workspace-root <path>]
  [--behavior-manifest <path>] [--min-score <score>]
  [--output <path>] [--runtime-root <path>] [--write]
```

`--run-id` resolves below the external `reports/agents` runtime directory.
`--report-dir` selects an explicit run directory. `--workspace-root` defaults to
the current directory and owns behavior-manifest resolution. Legacy manifest
paths under `agents/evals/` resolve to `eval/definitions/` with a deprecation
warning that identifies the Rust call site.

`--write` atomically writes the report beneath an explicit `--runtime-root` or
the configured `AGENT_CANON_RUNTIME_ROOT`. Without `--write`, the evaluator
prints status and score lines without creating the report.

## Artifact selection and scoring

`team_manifest.yaml` selects `roles[].required_outputs`; `artifacts` records materialized paths. Missing required output in the list or on disk fails the 8-point completeness criterion; an absent/invalid selection is a revise blocker.

The 10-point planning criterion evaluates only selected `schedule.md` and `work_log.md` (neither selected → 10; selected missing/invalid → 0). A schedule needs nonempty stage-plan, clause-coverage and planned-work-unit sections and a planned-work-unit table row. A log needs a nonempty `## Entries` with a bullet. Other checks still run: traceability, monitoring/tool warnings, orchestration, review/closeout, dependencies, feedback/failure evidence and manifest behavior criteria.
