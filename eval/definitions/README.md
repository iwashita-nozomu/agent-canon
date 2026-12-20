<!--
@dependency-start
contract data
responsibility Documents tracked Eval definitions, producer routes, and their evidence limits.
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md issue-derived eval case contract
upstream design ../../documents/runtime/runtime-log-archive.md external collection and archive contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs routes the native Eval commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs evaluates Codex roles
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

Scheduled collection produces Codex role reports. Historical workflow-selection
reports remain readable when present.

| Source | Evidence | Route |
| --- | --- | --- |
| [`agent_behavior_eval.toml`](agent_behavior_eval.toml) | Scores recorded behavior and closeout evidence for one selected run. It checks the evidence in the report or run bundle, not unrecorded actions. | `tools/bin/agent-canon run-evaluation` with one of `--run-id` or `--report-dir`; see the native [CLI entrypoint](../../tools/runtime/dispatch/agent-canon/src/main.rs) for options. |
| [`../fixtures/agent-behavior/scenarios.json`](../fixtures/agent-behavior/scenarios.json) | Fixed synthetic positive and negative cases for target/revision, grounding, artifact completion, delegation progress/scope, implementation contracts, metric missingness, and EMMA scope/action decisions. The opt-in route performs bounded local file operations, records actual before/after bytes and artifact readbacks, and calibrates the machine oracles; it does not run an agent or adopt a live candidate. Unmeasured token, cost, and memory counters remain unknown. | `tools/bin/agent-canon run-evaluation --scenario-fixtures`; add `--write --runtime-root <external-root>` to store the existing `agent_evaluation.md` report. `cargo test --test agent_behavior_scenarios_native` exercises the generic operations; `cargo test --test run_evaluation_native opt_in_scenario_fixture_mode_executes_and_reads_back_the_existing_report_artifact` exercises the EMMA gate through that same route. |
| [`evaluate-codex-agent-roles`](../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs) | Registered role TOMLs, cost buckets, required prohibitions, routing order, and optional bounded runtime metrics. | Included in bootstrap `eval collect`; the direct producer is `tools/bin/agent-canon evaluate-codex-agent-roles`. |
| [`issue_eval_manifest.toml`](issue_eval_manifest.toml) | Issue-derived expected and forbidden routes, oracle types, and linked rules. This is a regression-case registry, not a runtime producer. | Follow the [issue-feedback route](#protocol-feedback-boundary); `eval collect` does not execute these cases. |
| [`eval_result_families.toml`](eval_result_families.toml) | Filename, run-ID, and checker contracts for accumulated Markdown reports plus the optional runtime-local OAT JSONL family. | Validated by native `eval-accumulation-check`; the historical OAT family is selected explicitly, remains local, and is not a benchmark report or archive publication. |

## Evidence limits

- **Roles:** Optional `--runtime-log` fields such as agent, tokens, latency,
  retries, interventions, format violations and output use are observed only.
  `eval collect` omits runtime metrics; status is `ROLE_RUNTIME_METRICS_STATUS=missing`,
  totals `null`.
- **Behavior:** Scores recorded actions only. Canonical `agent-canon.behavior-event.v1`
  binds `workflow_attribution_kind` to owner/context and `prompt_capture_status`
  to redacted excerpt, digest, count and truncation. Legacy rows are migration
  warnings; see [event fields](../../templates/agents/workflow_monitoring.md).
- **Synthetic:** Fixture actions/readbacks supply facts and hashes from temporary
  files. Abstraction stays `review_required`. Calibration is not live behavior,
  reliability or archived evidence.
- **Review:** [Frozen fixtures](../fixtures/change-review/) cover original,
  repair, targeted recheck, host interruption and OCR `.env` boundary. Run the
  [independent fixture checks](../../tests/agent_tools/test_review_case_fixtures.sh);
  keep [oracle](../fixtures/change-review/oracle.md) out of evaluator context.
  These fixtures and issue rubrics are not live precision/recall or collections.

## Behavior Eval Closeout Gate

Use the [collection and archive route](../../documents/runtime/runtime-log-archive.md#collection-contract)
for accumulated role reports; `collection.json` and producer logs belong in
the external spool. Sync only when publication is selected, and require
remote readback. The [Eval skill](../../agents/skills/agent-eval-accumulation.md)
owns failure and status; `eval-accumulation-check` validates report families and
artifact identity, not live task routing. See
[main-change collection](../../documents/runtime/runtime-log-archive.md#main-change-eval-collection)
for CI; collection is not publication.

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
