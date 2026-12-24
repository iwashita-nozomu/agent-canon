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
downstream implementation ../../.codex/personal/skills/runtime-log-repair/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Required Flow

Use [log analysis](agent-log-analysis.md) to trace events to their owner. Check the original event; absence is not failure.
Route selection, collection and delivery to [task routing](task-routing.md), [eval accumulation](agent-eval-accumulation.md) and the archive publisher.
Repair the shared cause once. Reproduce at the original entrypoint, checking event, result and attribution against the preserved failure.
