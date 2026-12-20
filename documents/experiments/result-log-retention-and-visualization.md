<!--
@dependency-start
contract reference
responsibility Defines retention and visualization rules for result logs and reports.
upstream design ../conventions/coding-conventions-logging.md defines JSONL logging conventions
downstream design experiment-report-style.md defines human-readable experiment reports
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

- Owns storage classes, bundle shape, visualization rules, retention rules, and
  closeout evidence for result logs and reports.
- Main path: Storage Classes, Required Bundle Shape, Visualization Rules,
  Retention Rules, and Closeout Evidence.
- Read this before deciding where run artifacts, summaries, and images,
  or report evidence should live.
- Boundary: external runtime hook JSONL and accumulated eval archive branch
  policy are owned by [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md).

## Storage Classes

- `reports/agents/<run-id>/` stores source-repo-local agent workflow evidence,
  reviews, validation, monitoring, and closeout material. `runtime-log-archive-git
  sync` copies those run bundles into the external log archive under
  `agent-reports/<repo-key>/<run-id>/` for accumulated retention.
- `reports/` stores repo-wide automation reports, dependency reviews, lint
  reports, merge audits, and other project-level checks.
- external runtime hook JSONL, accumulated eval reports, Codex runtime summaries,
  and archived agent run reports live under
  `.agent-canon/log-archive/...` as defined by
  [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md).
- `experiments/<topic>/result/<run-id>/raw/` is ignored scratch for active raw
  experiment outputs, JSONL, HLO dumps, and other producer-owned evidence.
- `experiments/<topic>/result/<run-id>/summary/` stores compact summaries,
  case records, manifests, snapshots, visualization status, and failure evidence.
- `experiments/<topic>/result/<run-id>/logs/` stores per-run stdout/stderr,
  tool, checker, and diagnostic logs that are not the managed wrapper `run.log`.
- The configured annex worktree stores a selected raw-only archive at
  `experiments/<topic>/raw/<variant>/<run-id>.tar.gz`. Its embedded manifest
  records the raw files and checksums of the tracked `summary/summary.json` and
  `run_manifest.json`. A reader-facing report remains a separate artifact and
  is not saved into the raw archive by default. Git tracks the archive's annex
  reference; transfer the payload to and read it back from the configured
  annex destination.
- `experiments/<topic>/visualization.py` is the sole topic visualization entry. Its renderer may
  produce deterministic HTML/SVG/PNG beside the summary artifacts; the default template has no notebook.
- `experiments/<topic>/report/<run-id>.md` stores the human-readable experiment report.
- `topic`, `variant`, and `run_name` form the immutable
  `agentcanon.experiment-run-identity/v2` nested identity in every manifest.
- `experiments/<topic>/result/LATEST.<variant>.json` and
  `LATEST.<variant>.md` are the variant-scoped latest-result pointers. The
  flat result root contains no global `LATEST.json` fallback.
- Latest selection and the JSON/Markdown pair publication execute under one
  result-root lock with a variant-specific generation check. An explicit older
  run cannot overwrite a newer pointer, and a failed second replacement restores
  the first file so the pair is never left with mixed identities or temporary
  files. Different variants keep independent pointer pairs.
- `tests/logs/[YYYYMMDD]-[HHMMSS]/` stores test-run raw logs, JSONL extracts,
  and exit-code records.

The location of a file does not change its retention class: wrapping raw
results in a report archive does not make them reader-facing evidence.

## Required Bundle Shape

Every retained run directory should contain the smallest useful set below.

- `manifest.json`: run identity, command, commit, branch, host/runtime,
  start/end time, tool versions, and paths to raw outputs.
- `summary/summary.json`: compact pass/fail, metrics, counts, and primary artifact paths.
- `summary/cases.jsonl`: terminal case records and typed failure fields.
- `events.jsonl`: one JSON object per event or measurement when event-level
  data is useful.
- `README.md` or `report.md`: short reader-facing entrypoint when the directory
  is not obvious from the parent report.

Long raw logs may be retained as `*.raw.txt`, but the closeout evidence must
point to `summary/summary.json`, `summary/cases.jsonl`, or reader-facing Markdown summary.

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

For ad hoc local inspection, select the needed fields with jq. When a Markdown
table is useful, use Pandoc's CSV reader, not a custom formatter:

```bash
set -o pipefail
jq -nr '(["case","status"], (inputs | [.case,.status])) | @csv' "$selected_jsonl" |
  pandoc -f csv -t gfm
```

For HLO metadata counts, query the existing JSONL (bounded input for `-s`):

```bash
jq -s 'map(select(type == "object" and (.dialect | type == "string"))) |
  group_by(.dialect) | map({dialect: .[0].dialect, records: length})' "$selected_hlo_jsonl"
```

These examples are views, not a fixed summary schema or run acceptance. For
operation counts use the producer's parser and prescribed tally. Do not use failed
pipeline output, publish raw logs, or pass irrelevant/private columns into a report.

Other helper commands:

```bash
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

When removing experiment code, use the recorded execution commit, source path,
and run configuration to identify results produced by that code. Remove those
results in the same change as the code. When review confirms a mathematical
error in the experiment scope, comparison conditions, or implementation,
trace the error from the agreed definitions and actual execution to the
affected runs or cases and remove their results at discovery.

Remove the affected run outputs and archive copies, along with dependent
summaries, aggregates, figures, and claims from reports. Rebuild mixed outputs
from valid retained runs. Point both latest-result files to verified retained
results or remove the pair when they still reference a withdrawn run.

Record the cause and affected runs briefly in the existing experiment note.
Use the archive preservation rules below for valid retained results, including
correctly measured unfavorable outcomes.

## Experiment Archive And Summary Retention

Keep active raw logs in ignored scratch. For a result selected for retention,
preserve the executable source at its recorded commit with the topic/config and
input identity, command/environment, and logs needed to reproduce or interpret
the run.

Compress the selected materials at the topic's archive path, then add the
archive with `git annex add <archive-path>`. Git commits the annex reference and
summary metadata, not a bulky raw payload. Transfer the payload through the
configured annex destination and confirm that it is retrievable; a Git push
alone does not establish payload transfer.

For retained results, keep the completed `summary.md` in `main` with the
archive retrieval method, execution commit, results, and limits. Before closing
the branch, confirm that its retained execution source and archive are
retrievable and record any missing expected summary paths in the target Issue.
Keep shared models, helpers, execution infrastructure, and regression tests.
Closed verification or diagnosis has its own scope and is distinct from an
active experiment.

## Closeout Evidence

Before user-facing completion, record:

- command used to create the run/log artifact;
- raw output path;
- summary/report path;
- visualization path if one exists;
- retention decision: `tracked`, `ignored`, `external`, or `deleted-after-use`;
- reviewer or mechanical gate that consumed the artifact.

If the artifact is deleted after use, the closeout artifact must retain enough
summary evidence to support the final claim.
