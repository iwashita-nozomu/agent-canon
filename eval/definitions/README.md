<!--
@dependency-start
contract data
responsibility Documents tracked Eval definitions, producer routes, and their evidence limits.
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md issue-derived eval case contract
upstream design ../../documents/runtime/runtime-log-archive.md external collection and archive contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs routes the native Eval commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/workflow_selection_eval.rs evaluates workflow selection
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs evaluates Codex roles
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/skill_shim_evaluation.rs produces shim evidence
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation.rs runs the accumulated producer set
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs checks archived families
@dependency-end
-->

# Eval Definitions

This page routes the tracked Eval manifests and producers. The source/result
boundary is documented in [eval/README.md](../README.md), and the external
archive contract is documented in
[runtime-log-archive.md](../../documents/runtime/runtime-log-archive.md).
The old [`agents/evals/`](../../agents/evals/README.md) path is a compatibility
stub.

## Reader Map

Choose the route for the evidence needed. The accumulated `eval collect` route
covers only the Codex role and workflow-selection producers; other routes are
separate and are not implied by collection.

| Source | Evidence | Route |
| --- | --- | --- |
| [`agent_behavior_eval.toml`](agent_behavior_eval.toml) | Scores recorded behavior and closeout evidence for one selected run. It checks the evidence in the report or run bundle, not unrecorded actions. | `tools/bin/agent-canon run-evaluation` with one of `--run-id` or `--report-dir`; see the native [CLI entrypoint](../../tools/runtime/dispatch/agent-canon/src/main.rs) for options. |
| [`../fixtures/agent-behavior/scenarios.json`](../fixtures/agent-behavior/scenarios.json) | Fixed synthetic positive and negative cases for target/revision, grounding, artifact completion, delegation progress/scope, implementation contracts, metric missingness, and EMMA scope/action decisions. The opt-in route performs bounded local file operations, records actual before/after bytes and artifact readbacks, and calibrates the machine oracles; it does not run an agent or adopt a live candidate. Unmeasured token, cost, and memory counters remain unknown. | `tools/bin/agent-canon run-evaluation --scenario-fixtures`; add `--write --runtime-root <external-root>` to store the existing `agent_evaluation.md` report. `cargo test --test agent_behavior_scenarios_native` exercises the generic operations; `cargo test --test run_evaluation_native opt_in_scenario_fixture_mode_executes_and_reads_back_the_existing_report_artifact` exercises the EMMA gate through that same route. |
| [`workflow_selection_eval.toml`](workflow_selection_eval.toml) | Deterministic prompt-intake cases for expected workflow, skill, and tool labels; the manifest fixes 525 generated cases. Classification output does not prove that a live session invoked the selected skill or tool. | Included in bootstrap `eval collect`; the direct producer is `tools/bin/agent-canon evaluate-workflow-selection`. Use session evidence for actual invocations. |
| [`evaluate-codex-agent-roles`](../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs) | Registered role TOMLs, cost buckets, required prohibitions, routing order, and optional bounded runtime metrics. | Included in bootstrap `eval collect`; the direct producer is `tools/bin/agent-canon evaluate-codex-agent-roles`. |
| [`skill_runtime_shim_eval.toml`](skill_runtime_shim_eval.toml) | Six answer-free packets for route-golden and fresh-packet evaluation. The checked-in [measurement JSON](../fixtures/skill-runtime-shim/measurements/fixture-measurement.json) is a static fixture, not a generated measurement. | `tools/bin/agent-canon skill-shim-evaluation` supports `route-golden`, `packets`, and `tokens`; see the [shim materialization contract](../../documents/design/skill-runtime-shim-materialization.md) for inputs and outputs. |
| [`issue_eval_manifest.toml`](issue_eval_manifest.toml) | Issue-derived expected and forbidden routes, oracle types, and linked rules. This is a regression-case registry, not a runtime producer. | Follow the [issue-feedback route](#protocol-feedback-boundary); `eval collect` does not execute these cases. |
| [`eval_result_families.toml`](eval_result_families.toml) | Filename, run-ID, and checker contracts for accumulated Markdown reports plus the optional runtime-local OAT JSONL family. | Validated by native `eval-accumulation-check`; the OAT family is selected explicitly, remains local, and is not a benchmark report or archive publication. |

## Evidence limits

- **Workflow selection:** the producer checks static classification against
  manifest labels. Use session evidence to establish which skills and tools
  were actually invoked.
- **Codex roles:** the role producer checks registered configuration,
  model/reasoning cost buckets, prohibitions, and routing order. Optional
  `--runtime-log <path>` metrics are limited to recorded fields such as
  `agent`, `tokens`, `latency_ms`, `retry_count`, `parent_intervention`,
  `format_violation`, and `output_used`. Without runtime metrics the
  configuration result remains available with
  `ROLE_RUNTIME_METRICS_STATUS=missing`; compact runtime totals are `null`.
  `eval collect` does not pass `--runtime-log`, so it does not supply those
  optional metrics by itself.
- **Recorded behavior:** `agent_behavior_eval.toml` scores evidence present in
  the selected run. It cannot establish actions omitted from that evidence.
  New behavior-event rows use `agent-canon.behavior-event.v1`; the accumulation
  checker requires `workflow_attribution_kind` to match its owner/context lists
  and `prompt_capture_status` to match redacted excerpt, digest, character-count,
  and truncation fields. Legacy behavior-shaped rows remain migration warnings,
  not canonical evidence. See the [workflow monitoring event fields](../../templates/agents/workflow_monitoring.md).
- **Synthetic behavior scenarios:** `scenarios.json` separates request inputs,
  fixture actions, and expected verdicts for a bounded calibration suite. The
  opt-in route performs the fixture reads/writes in a temporary directory,
  derives hashes and state readbacks from those results, and writes only through
  the existing Eval report boundary. It checks fixed facts, readbacks, progress
  changes, scope, typed-boundary contracts, and recorded metrics. Abstraction
  judgments remain `review_required`; this execution validates the oracles, not
  live-agent behavior, repeated-trial reliability, or an archived run result.
- **Shim and issue cases:** the checked-in shim measurement JSON is a fixture;
  generated measurements are external artifacts. The `packets` route keeps the
  expected-route oracle separate from evaluator-facing prompts, and `tokens`
  requires supplied host-evaluation observations. Issue-manifest rows capture
  reusable expectations but are not executed by `eval collect`.
- **Review cases:** [`change-review/`](../fixtures/change-review/) contains
  frozen contract and boundary patches, a proposed repair, a focused
  recheck with prior finding identity, and an interrupted-host coverage record.
  Independent boundary checks cover the normal caller API, the regression and
  repair, and the distinct recheck regression. The rule-data case includes a
  `.env` fixture for the OCR data-boundary check.
  Run [`test_review_case_fixtures.sh`](../../tests/agent_tools/test_review_case_fixtures.sh)
  for independent caller, boundary, recheck, and interruption-fixture checks.
  Keep [`oracle.md`](../fixtures/change-review/oracle.md) out of evaluator context.
  These inputs and the linked Issue-manifest rubrics do not execute a reviewer
  or establish general precision/recall; live review observations remain
  external to `eval collect`.

## Behavior Eval Closeout Gate

Use bootstrap collection when accumulated role and workflow-selection reports
are required. The command writes producer logs and `collection.json` to the
external runtime spool.

Set `BOOTSTRAP` to the installed source's absolute `bootstrap.sh` path, and set
`ROOT`, `TARGET`, and a unique `RUN_ID` to the authorized control root, target
repository, and run identity:

```bash
"$BOOTSTRAP" --control-parent-root "$ROOT" \
  eval collect --root "$TARGET" --run-id "$RUN_ID"
"$BOOTSTRAP" --control-parent-root "$ROOT" \
  eval sync --run-id "$RUN_ID"
```

Run `eval sync` when the selected work requires archive publication. It hands
the collection to the host archive adapter; successful publication requires
remote readback. For the checker, failure handling, and publication status,
follow the [Eval accumulation Skill](../../agents/skills/agent-eval-accumulation.md).
`eval-accumulation-check` validates the declared report families and their
artifact identity; it does not prove that a route was followed in a live task.

The CI route follows the same boundary: [static gates](../../.github/workflows/agent-canon-static-gates.yml)
collect on `push` to `main`, while pull requests run the selected static `eval`
unit. The [runtime dashboard workflow](../../.github/workflows/agent-runtime-dashboard.yml)
collects on scheduled or manual runs and skips pull requests. CI collection is
not remote publication; the host archive adapter owns that step. See the
[main-change collection contract](../../documents/runtime/runtime-log-archive.md#main-change-eval-collection).

## Protocol Feedback Boundary

Protocol observations remain distinct from the registered Eval report families.

| Boundary | Record or owner |
| --- | --- |
| Hook/tool review | Record `hook_tool_feedback=reviewed` and `protocol_feedback_reason=...` in the applicable run evidence. |
| Parent/subagent update | Record `parent_protocol_update=<applied|recorded|not_required>` and `subagent_protocol_update=<applied|recorded|not_required>`. |
| Hook archive identity | Use unique `hook_run_id` values under the external archive's `hook-runs/<repo-key>/<runtime-namespace>/<hook-name>.jsonl`. |
| Legacy result paths | `agents/evals/results/` is only a migration input for old results; new results use the external runtime spool and archive. |

For a new issue-derived case, use the [Eval issue form](../../.github/ISSUE_TEMPLATE/eval-capture.yml),
which is sourced from the [canonical template](../../templates/documents/github/issue/eval-capture.yml).
Follow the [prompt and skill evaluation checklist](../../documents/codex/prompt-skill-evaluation-checklist.md)
and [issue label taxonomy](../../documents/operations/issue-label-taxonomy.md), then add a reusable
case to `issue_eval_manifest.toml`. The [manifest coverage test](../../tests/agent_tools/test_issue_eval_manifest.py)
checks issue coverage and unique IDs; it does not execute rubric cases.

## Improvement guide evidence

The [improvement guide](../../tools/runtime/dispatch/agent-canon/src/agent_runtime_dashboard.rs)
reads existing private Issue references, knowledge, Eval reports, and archived
hook observations. Its [workflow](../../.github/workflows/agent-improvement-guide.yml)
runs on selected producer/test paths or manual dispatch; it does not create
Issues or authorize repairs. Candidate, feedback, and selection counts overlap
and have no shared required-selection denominator, so the guide is a diagnostic
index rather than a routing-gap score. Confirm a violated contract and its
cause before choosing a repair owner.

For one explicitly selected completed run, pass `--observation <path>` to
`generate-agent-improvement-guide`. The path must name one public or synthetic
`agent-canon.completed-run-observation.v1` artifact under the external runtime.
The default guide run does not scan for these observations. The artifact carries
step identities, fingerprints, evidence locators, and any selected review; it
does not carry transcripts or tool-output text. Repeated query/result
fingerprints and recovery remain observations until a selected review cites a
supported cause with a specific reason. Optional measured latency, retry, tool
call, and token counts are reported only when supplied; missing metrics remain
unknown. A prompt-gap review is a read-only input
to `empirical-prompt-tuning`; its supplied instruction revision and nearby cases
are required, and the guide does not apply or retain a candidate.
The strict input contract is implemented in
[`prompt_revision_candidates.rs`](../../tools/runtime/dispatch/agent-canon/src/prompt_revision_candidates.rs).
