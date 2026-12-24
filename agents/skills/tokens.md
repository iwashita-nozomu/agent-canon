# tokens
<!--
@dependency-start
contract skill
responsibility Owns token budget, equivalent baseline, role footprint, and efficiency decisions for Codex repository work.
upstream design ../canonical/CODEX_WORKFLOW.md task execution and closeout contract
upstream design ../canonical/CODEX_SUBAGENTS.md subagent routing and role contract
upstream design ../COMMUNICATION_PROTOCOL.md bounded context and handoff contract
upstream implementation ../../.codex/config.toml shared runtime limits and defaults
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs produces role configuration and runtime evidence
downstream design ./structure-refactor.md repairs independently activated responsibilities coupled into one read
downstream design ./agent-log-analysis.md structured token evidence routing
downstream design ./agent-eval-accumulation.md accumulated eval evidence route
@dependency-end
-->

## Task workflow

Use active limits and role settings for configuration. Read only explicitly selected local session JSONL files. For each file, keep the final cumulative usage, not the sum of successive snapshots:

```bash
jq -nc 'reduce inputs as $e ({events:0,usage:null};
  if $e.type=="event_msg" and $e.payload.type=="token_count" then
    .events+=1 | .usage=$e.payload.info.total_token_usage
  else . end) |
  .usage |= if type=="object" then
    {input_tokens,cached_input_tokens,output_tokens,reasoning_output_tokens,total_tokens}
    | with_entries(.value |= if type=="number" and .>=0 and .==floor then . else null end)
  else null end' "$session_file"
```

Keep missing totals as unmeasured, not zero. Use `jq` on these totals for sums, averages or candidate/baseline ratios of matched completed work; do not impose a fixed passing ratio.
Inspect exclusions, repeated inputs, output, retries and children; match `rtk gain -H` to commands before attributing savings.
Fix the largest avoidable cost and compare completed work, quality, side effects and handoff in [matched evaluations](empirical-prompt-tuning.md#workflow).

## Quantitative claims

Count final cumulative usage once per session, including failures and children. Reasoning is output; apply [model and tier rates](https://help.openai.com/en/articles/12642688-chatgpt-rate-card-for-plus-pro-and-business) per million tokens.

`((input - cached) * input_rate + cached * cached_rate + output * output_rate) / 1_000_000`

Report units, rates, observed totals and gaps. Do not equate file or command-output size with billed usage.
