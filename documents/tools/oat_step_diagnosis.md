<!--
@dependency-start
contract tool
responsibility Defines the opt-in OAT step-diagnosis request, provider, and artifact contract.
upstream design ../../agents/skills/agent-log-analysis.md owns evidence interpretation and repair boundary
upstream design ../../eval/definitions/eval_result_families.toml owns the optional local result family
upstream design ../runtime/runtime-log-archive.md keeps runtime artifacts outside source trees
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/oat_diagnosis.rs validates cohorts and writes diagnosis records
upstream implementation ../../tools/runtime/python-provider/src/oat_runtime.rs invokes the pinned OAT implementation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_runtime_dashboard.rs reads local diagnostic records
@dependency-end
-->

# OAT Step Diagnosis

`oat-step-diagnosis` is an explicitly selected, offline producer that applies
One-class Agent Tracing (OAT) to a caller-provided cohort. It uses a clean
checkout of the official [OAT repository](https://github.com/deeplearning-wisc/OAT)
at `7aeefc14c7eacb53560b154fbf7e7ac112e980d2`; the upstream implementation is
MIT licensed. AgentCanon does not vendor that source.

The command does not read Codex session storage, discover traces, or collect
logs. The caller supplies one JSON request with the selected visible fields.
The input bundle includes only question text, structured tool-event summaries,
assistant output, original step IDs, evidence locators, and outcome-rubric
references. Hidden reasoning and private session storage are outside the
request contract. A metadata-only approved trace export can anchor `run_id` and
task grouping, but it does not supply question or step text; the caller must
provide those allowed visible fields in this cohort.

## Request

```json
{
  "schema": "agent_canon.oat_request.v1",
  "mode": "failure_attribution",
  "corpus_revision": "approved-corpus-2026-12-r1",
  "proxy_model_revision": "0123456789abcdef0123456789abcdef01234567",
  "tokenizer_revision": "0123456789abcdef0123456789abcdef01234567",
  "conformal_alpha": 0.2,
  "seed": 17,
  "splits": {
    "train": [{
      "run_id": "success-001", "task_group_id": "task-family-001",
      "outcome": "success", "rubric_id": "rubric-v1",
      "outcome_locator": "rubric/result", "question": "Visible task question",
      "original_step_ids": ["tool-1", "assistant-2"],
      "steps": [
        {"step_id":"tool-1","evidence_locator":"trace/steps/0","tool_event":{"tool_name":"search","status":"ok"}},
        {"step_id":"assistant-2","evidence_locator":"trace/steps/1","assistant_output":"Visible final output"}
      ]
    }],
    "model_selection": [{
      "run_id": "success-002", "task_group_id": "task-family-002",
      "outcome": "success", "rubric_id": "rubric-v1",
      "outcome_locator": "rubric/result", "question": "Visible task question",
      "original_step_ids": ["tool-1", "assistant-2"],
      "steps": [
        {"step_id":"tool-1","evidence_locator":"trace/steps/0","tool_event":{"tool_name":"search","status":"ok"}},
        {"step_id":"assistant-2","evidence_locator":"trace/steps/1","assistant_output":"Visible final output"}
      ]
    }],
    "calibration": [{
      "run_id": "success-003", "task_group_id": "task-family-003",
      "outcome": "success", "rubric_id": "rubric-v1",
      "outcome_locator": "rubric/result", "question": "Visible task question",
      "original_step_ids": ["tool-1", "assistant-2"],
      "steps": [
        {"step_id":"tool-1","evidence_locator":"trace/steps/0","tool_event":{"tool_name":"search","status":"ok"}},
        {"step_id":"assistant-2","evidence_locator":"trace/steps/1","assistant_output":"Visible final output"}
      ]
    }],
    "targets": [{
      "run_id": "failure-001", "task_group_id": "task-family-004",
      "outcome": "failure", "rubric_id": "rubric-v1",
      "outcome_locator": "rubric/result", "question": "Visible task question",
      "original_step_ids": ["tool-1", "assistant-2"],
      "steps": [
        {"step_id":"tool-1","evidence_locator":"trace/steps/0","tool_event":{"tool_name":"search","status":"error"}},
        {"step_id":"assistant-2","evidence_locator":"trace/steps/1","assistant_output":"Visible final output"}
      ]
    }]
  }
}
```

Each split must be non-empty. `train`, `model_selection`, and `calibration`
traces must have rubric-confirmed successful outcomes. Their `task_group_id`
values must be disjoint from each other and every target group. A
`failure_attribution` target must have a rubric-confirmed failure. `detection`
may include successful, failed, or unknown outcomes.

Use the approved exported `trace_id` as `run_id` when the trace is qualified by
the existing agent-loop trace export. That export contains only trace identity,
agent label, and timestamp; it does not supply the question or visible step
summaries, so those remain explicit cohort fields and are never recovered from
session files.

An annotated failure target may include `contributing_step_ids`. These IDs are
used only for step precision, recall, F1, and AUPRC when target coverage is
complete; the Rust adapter removes them before sending the request to OAT.
Successful detection targets report whether any step was selected and their
step false-positive rate only when coverage is complete. The artifact also
aggregates a run-level false-alarm rate over complete successful targets.

`original_step_ids` gives the complete source order. `steps` may omit an
unobservable event, but the omitted ID remains `unknown`. The provider may also
mark a suffix unknown when its tokenizer truncates the trajectory. It never
replaces a missing source ID with a generated sequence number. Each observable
step needs a stable `evidence_locator` and at least one of `tool_event` or
`assistant_output`. `tool_event` accepts only `tool_name`, `status`,
`input_summary`, `output_summary`, and `error_summary` string fields.

The model and tokenizer revisions must be the same immutable 40-character
revision. `--proxy-model` must point to the matching local Hugging Face
`snapshots/<revision>` directory. Model access runs with Hugging Face and
Transformers offline flags set; no download is attempted. `--device` defaults
to CPU. CUDA is used only when explicitly selected.
The pinned upstream loader enables `trust_remote_code`; use a local snapshot
whose model code you trust.

## Processing and interpretation

The adapter represents the question and visible step content with the selected
local proxy model's last-layer mean-pooled hidden states. It applies PCA with 64
components and fits PCA and latent normalization on `train` only. OAT is trained
on `train`, uses the separate `model_selection` group for early stopping, and
uses `calibration` for its conformal threshold. It uses the pinned OAT
question-conditioned gated Neural CDE, cubic control interpolation, Euler
solver, and trajectory median/MAD score normalization.

The offline comparators use the same supplied target set. `status_rule` selects
steps whose visible tool-event status is `error`, `fail`, `failed`, `failure`,
`timeout`, or `exception`, or whose visible `error_summary` is non-empty.
`simple_representation` computes squared L2 distance from the centroid of
train-success step vectors in the same train-fitted PCA space, applies the
same per-trajectory median/MAD score normalization, and calibrates its own
conformal threshold on the separate calibration split. Both comparators allow
empty predictions and have no top-k fallback. An LLM review baseline is marked
`not_run_offline`; this command does not call a remote or additional large
model for comparison.

Selection uses only `score > threshold`. There is no top-k fallback, including
for normal detection traces, so an empty candidate set is a valid result.
Target-batch CORAL alignment is disabled. The CP threshold is recorded, but the
artifact does not claim a formal false-positive guarantee for dependent steps
within a trajectory. A high score identifies an investigation candidate, not a
cause. Follow its original step locator and the existing
[`agent-log-analysis`](../../agents/skills/agent-log-analysis.md) evidence flow
before selecting a repair owner.

## Artifact and limits

The command appends one JSON record to the selected `oat-step-diagnosis`
Eval family at
`eval-results/oat-step-diagnosis/diagnoses.jsonl` under the explicit external runtime root, with
mode `0600`. The record contains step IDs, scores, thresholds, selected flags,
evidence locators, coverage, outcome-rubric references, model/calibration
revisions, split fingerprints, available annotated-target metrics, and phase
timings. Unknown steps carry `input_unobservable`, `extractor_truncated`, or
`extraction_failed` reasons. It does not contain trace text, failure labels, or
model weights. Hidden-state and weight caches are disabled; trusted model code
needed by Transformers is cached only in a per-process temporary directory and
removed before the provider returns.
The read-only runtime dashboard exposes the validated records in
`oat_step_diagnostics`. This local artifact is not published to the log archive
by this command.

No OAT model or Python package is downloaded or installed by AgentCanon. The
selected Python environment must already provide the pinned OAT dependencies
(PyTorch, TorchCDE, TorchDiffEq, Transformers, scikit-learn, NumPy, and their
declared dependencies). If the provider, packages, model, or calibration data
are unavailable, the command fails without writing a diagnosis record.

This producer computes OAT, status-rule, and centroid-baseline metrics on the
same supplied target set when required annotations are present. It does not run
published benchmark reproduction or claim performance for AgentCanon traces;
no model was trained and no held-out trace evaluation was run for this change.
LLM review comparisons, cold/warm cache timing, end-to-end latency, and peak
memory remain unmeasured. Published OAT benchmark figures are not local
results.
