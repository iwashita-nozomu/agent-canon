# runtime-log-repair
<!--
@dependency-start
contract skill
responsibility Documents runtime-log-repair for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design agent-log-analysis.md structured log analysis and finding route packets
upstream design ../../documents/runtime/runtime-log-archive.md runtime delivery and archive maintenance ownership
upstream design agent-eval-accumulation.md accumulated eval repair loop
upstream design result-artifact-writeout.md durable raw and summary artifact writeout
upstream design issue-finding-report.md durable issue candidate writing
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_runtime_log.rs owns the on-demand improvement guide
downstream implementation ../../.codex/personal/skills/runtime-log-repair/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Required Flow

Start with [log analysis](agent-log-analysis.md). Trace all affected events to
the responsible command, hook, workflow or instruction. Distinguish a missing
observation from a failed operation. Check the original event before acting
on a suggested cause.

Use [task routing](task-routing.md) for selection errors,
[eval accumulation](agent-eval-accumulation.md) for collection failures and
the archive publisher for delivery problems. Repair shared causes once.
Reproduce through the original entry point and confirm the expected event,
result and attribution. Preserve the original failure for comparison.
