<!--
@dependency-start
contract reference
responsibility Defines retention and visualization rules for result logs and reports.
upstream design ../conventions/coding-conventions-logging.md defines JSONL logging conventions
downstream design experiment-report-style.md defines human-readable experiment reports
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/result_logs/mod.rs converts JSONL to Markdown and summarizes HLO JSONL
downstream implementation ../../tools/validation/dependencies/docker_dependency_validator.sh validates runtime support
@dependency-end
-->

# Result Log Retention And Visualization

This document is the shared policy for result logs, run artifacts, summaries,
and visual outputs. It applies to agent runs, CI checks, experiments, benchmark
runs, and analysis tools.

This file owns storage classes and retention decisions. External runtime hook
JSONL and accumulated eval archive branch policy belong to
[documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md).

## Reader Map

Use this page for result storage and retention; [runtime archive](../runtime/runtime-log-archive.md) owns hook JSONL and accumulated eval branches.

## Storage Classes

`reports/agents/<run-id>/` holds agent workflow evidence and is archived under
`agent-reports/<repo-key>/<run-id>/`; `reports/` holds project-level checks.
External hooks/evals/runtime summaries follow [runtime archive](../runtime/runtime-log-archive.md);
`tests/logs/[YYYYMMDD]-[HHMMSS]/` holds raw test logs, JSONL extracts and exits.

For each `experiments/<topic>/result/<run-id>/`, use ignored `raw/` for producer
outputs, compact `summary/` for summaries/cases/manifests/snapshots/visualization
status/failures, and `logs/` for detailed stdout/stderr/tool/diagnostic logs
besides managed `run.log`. The only visualization entry is topic
`visualization.py`, not a notebook; the report is `experiments/<topic>/report/<run-id>.md`.

Annex raw-only archive: `experiments/<topic>/raw/<variant>/<run-id>.tar.gz`
with manifest of raw plus tracked summary/manifest checksums; keep report
separate. Every manifest has immutable `agentcanon.experiment-run-identity/v2`:
`topic`, `variant`, `run_name`.

Result pointer pair `LATEST.<variant>.json` and `LATEST.<variant>.md` is
variant-scoped without global fallback. One result-root lock enforces a
generation check, prevents an older run overwriting a newer one and restores
the first rename if the second fails. Variants are independent. Packaging raw
in a report archive does not change its retention class.

## Required Bundle Shape

Keep `manifest.json` (identity, command, commit/branch, host/runtime, times,
versions, raw paths), `summary/summary.json` (pass/fail, metrics and paths),
`summary/cases.jsonl` (terminal records with typed failures), and when useful
`events.jsonl` and a short reader entry. Long `*.raw.txt` may be retained under
the policy below; closeout points to the summary/case report, not raw alone.

## Visualization Rules

- Prefer text-first summaries for closeout gates, then link plots or HTML.
- Store graph/plot outputs beside the data that generated them.
- For experiment visualization, use `experiments/<topic>/visualization.py` and read data from the
  run's `raw/` and `summary/` directories. Do not use a notebook as the formal run launcher or
  config source of truth.
- Use deterministic formats (`svg`, `png`, `html`, `json`) and record the
  generation command in the manifest.
- For dependency and structural graphs, keep the source edges or DOT input with
  the rendered artifact.
- For HLO or compiler dumps, keep a compact JSON summary beside the raw dump.

Canonical helper commands:

```bash
tools/bin/agent-canon jsonl-to-md <input.jsonl> <output.md>
tools/bin/agent-canon summarize-hlo-jsonl <hlo.jsonl> > summary.json
agent-canon html-artifact-access <report.html>
git annex add <archive-path>
agent-canon update-latest-result experiments/<topic>/result --variant <variant>
dot -V
```

When an HTML report is produced on an SSH-reached HPC host or inside a container
on that host, use `tools/runtime/dispatch/agent-canon/src/html_artifact_access.rs` to record the
`python3 -m http.server` command, SSH tunnel command, and local browser URL. The
default bind address is `127.0.0.1`; use `--use-container-ip` when serving
directly from inside a container and tunneling to the container IP.

## Retention Rules

- Keep source-of-truth reports and summaries in tracked paths only when they are
  durable project knowledge or release evidence.
- Do not upload raw research outputs to GitHub, regardless of size or branch.
  This includes per-run logs, case-level output, checkpoints, and bundles that
  contain them. Keep them in approved external storage; GitHub may contain
  report summaries, presentation figures, and external archive references.
- Link-audit reports, transient Docker build logs, pycache, and local notebook
  checkpoints are runtime artifacts and remain outside the source checkout;
  clean their task-scoped external runtime directory before closeout.
- If a generated artifact is needed for review but should not be tracked, put
  its path and checksum in `verification.txt` or the experiment report.
- If a run-local `reports/agents/<run-id>/` bundle is needed after the current
  task, archive it mechanically with `runtime-log-archive-git
  archive-agent-report`; do not create a hand-written duplicate report in the
  source tree.
- For experiment source placement, follow
  [Branch Scope](../operations/BRANCH_SCOPE.md#experiment-topic-branch-scope).

### Withdraw experiment code and results

Trace code or a confirmed mathematical/protocol error to execution commit,
source, config and affected runs/cases. Withdraw their outputs, archive
copies and dependent summaries, figures and claims in the same change.
Rebuild mixed outputs from valid runs; repoint both latest files together or
remove the withdrawn pair. Record cause and run scope in the existing note,
retaining valid results including measured negative outcomes.

## Experiment Archive And Summary Retention

Keep active raw in ignored scratch. Retained results need executable commit,
topic/config/inputs, run command/environment and sufficient logs. Add the
raw-only archive with `git annex add <archive-path>`; commit metadata/reference,
transfer via the configured annex destination and verify retrieval independently
of Git push. Keep `summary.md` in main with retrieval, commit, results and limits.

Before closing a branch, verify source/archive retrieval and name any missing
summary paths in the Issue. Keep shared models, infrastructure and regression
tests. Closed verification/diagnosis remains distinct from active experiment.

## Closeout Evidence

Record producer command, raw and summary/report locations, visualization if any,
retention state (`tracked`, `ignored`, `external`, `deleted-after-use`) and the
consuming reviewer/gate. If raw is deleted, preserve sufficient summary evidence.
