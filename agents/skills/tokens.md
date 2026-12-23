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

Use active limits and role settings for configuration. For usage run
`agent-canon compare-codex-token-footprints --session-glob '<path>/*.jsonl'`.
Inspect exclusions, repeated inputs, output, retries and children; match `rtk gain -H` to commands before attributing savings.
Fix the largest avoidable cost and compare completed work, quality, side effects and handoff in [matched evaluations](empirical-prompt-tuning.md#workflow).

## Quantitative claims

Count final cumulative usage once per session, including failures and children. Reasoning is output; apply [model and tier rates](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business) per million tokens.

`((input - cached) * input_rate + cached * cached_rate + output * output_rate) / 1_000_000`

Report units, rates, observed totals and gaps. Do not equate file or command-output size with billed usage.
