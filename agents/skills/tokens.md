# tokens
<!--
@dependency-start
contract skill
responsibility Owns token budget, equivalent baseline, role footprint, and efficiency decisions for Codex repository work.
upstream design ../canonical/CODEX_WORKFLOW.md task execution and closeout contract
upstream design ../canonical/CODEX_SUBAGENTS.md subagent routing and role contract
upstream design ../COMMUNICATION_PROTOCOL.md bounded context and handoff contract
upstream implementation ../../.codex/config.toml shared runtime limits and defaults
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs equivalent session comparison
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs produces role configuration and runtime evidence
downstream design ./structure-refactor.md repairs independently activated responsibilities coupled into one read
downstream design ./agent-log-analysis.md structured token evidence routing
downstream design ./agent-eval-accumulation.md accumulated eval evidence route
@dependency-end
-->

## Reader Map

- Purpose: locate avoidable context or token work without changing the task
  contract.
- Use When: token/context diagnosis is requested or repeated inefficiency is
  observed; task size alone is not a trigger.
- Boundary: the caller supplies the task context; existing owners define metric,
  collection, and runtime routes.

## Task workflow

For a budget or configuration question, consult the relevant limits under
[Conditional owner routes](#conditional-owner-routes). No session collection or
comparison is needed unless usage or efficiency is being measured.

1. For measured usage, run `agent-canon compare-codex-token-footprints --session-glob '<path>/*.jsonl'`
   for a selected period. Its summary
   counts each session's final cumulative total once when `total_tokens` is a
   present, non-negative JSON integer. Missing, negative, boolean, fractional,
   or otherwise invalid totals are unmeasured and excluded; inspect the reported
   valid and excluded counts before interpreting the aggregate. A summary with
   exclusions is marked `partial`. Inspect the highest-total
   sessions in the optional `--report-out` table, then read their session
   metadata and tool calls. Separate cached input, fresh input, output and
   repeated work before choosing an owner. Include session preparation when
   assessing a delegated workflow.
2. Repair observed waste at the existing owner. Use
   [bounded reads](agent-orchestration.md#owner-first-read-trace). For a long
   Skill whose relevant section is known, use
   `agent-canon skill-document-reader chunk --path <skill-path> --heading '<section>' --max-bytes <limit>`
   and follow `next_offset` while that
   section remains relevant. Carry source revision, affected definitions,
   consumers and accepted decisions into a selected handoff. A completed
   independent work unit can continue in a fresh session with that context.
3. For a measured reduction, compare equivalent requests, source, model,
   authority and required outcomes under
   [empirical-prompt-tuning](empirical-prompt-tuning.md#workflow). Use actual
   session counters and completed outputs. For equivalent results, prioritize
   the largest avoidable cost across the whole task, including retries and
   delegated work. If RTK is installed, compare tool output with `rtk gain -H`
   before attributing savings to automatic filtering.

RTK is optional. Use the [upstream setup for Codex](https://github.com/rtk-ai/rtk)
and review the hook in Codex before enabling it. AgentCanon does not install
RTK or modify its hooks.

## Quantitative claims

A reduction claim needs equivalent before-and-after sessions with usable
outputs and actual counters. Include the full workflow, including handoff
preparation. Smaller text alone is a candidate mechanism. Report missing
measurements as `unmeasured`.

Use the applicable [Codex rates](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business)
for each model and service tier. With rates per million tokens, estimate
`((input - cached) * input_rate + cached * cached_rate + output * output_rate) / 1_000_000`.
Reasoning tokens already count toward output. Sum per-run costs, including
failed attempts. State the rate basis and unit. If rates or usage are missing,
report the known components and mark the total unmeasured.

## Conditional owner routes

- For a budget or runtime-limit question, consult `.codex/config.toml` and the
  relevant task family only as needed. Team, role, and context choices belong to
  `$agent-orchestration` and `$subagent-bootstrap`.
- Use `tools/bin/agent-canon evaluate-codex-agent-roles` when role
  attribution is unresolved. For an accumulated trend, read the selected existing
  logs; run collection or repair through `$agent-eval-accumulation` only when
  selected.
- For unresolved log interpretation, use `$agent-log-analysis` with bounded
  evidence. Durable output uses `$result-artifact-writeout` when requested.
- If mixed file responsibilities force unrelated reading, use
  [structure-refactor](structure-refactor.md#overloaded-documents) when a
  responsibility change is warranted. Use the existing
  [communication protocol](../COMMUNICATION_PROTOCOL.md) for a selected handoff;
  do not introduce a context capsule, manifest, schema, or new gate.

## Closeout

Answer in the caller's requested form, separating observation from inference
and stating limits that affect the conclusion. For measured savings, identify
the actual sessions and equivalence basis. Token evidence does not replace
required task validation or authorized delivery.
