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

## Task workflow

For configuration questions, use the active limits and role settings.
For measured usage, run
`agent-canon compare-codex-token-footprints --session-glob '<path>/*.jsonl'`.
Check exclusions and inspect high-cost sessions for repeated input, tool output,
retries and delegation. Match RTK history (`rtk gain -H`) to the commands
before attributing savings to filtering.

Fix the largest avoidable cost at its source. Use
[matched evaluations](empirical-prompt-tuning.md#workflow) to compare
completed work, including quality, side effects and handoff costs.

RTK is optional. Use [upstream Codex setup](https://github.com/rtk-ai/rtk) and
review the hook before enabling it. Existing host settings stay in place.

## Quantitative claims

Count each session's final cumulative usage once, including failures and
children. Apply the [model and tier rates](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business)
per million tokens. Reasoning is included in output.

`((input - cached) * input_rate + cached * cached_rate + output * output_rate) / 1_000_000`

Report the unit, rate basis, observed totals and missing coverage. Distinguish
file size, command output and actual model usage.
