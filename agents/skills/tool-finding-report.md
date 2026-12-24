# tool-finding-report

<!--
@dependency-start
contract skill
responsibility Documents tool-finding-report for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design result-artifact-writeout.md raw result and summary artifact policy
upstream design report-writing.md reader-facing evidence report policy
downstream design refactor-loop.md consumes finding packets for repair slices
downstream implementation ../../.codex/personal/skills/tool-finding-report/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Procedure

Use existing findings or run the selected tool on the affected scope. Read back inputs, environment, exit status and coverage; trace symptoms via [dependency analysis](dependency-analysis.md#method).

## Finding Packet

For each distinct cause record location, reachable consequence, requirement and confirmation status. Distinguish coverage limits from tool failures; preserve exit codes.
Use [result writeout](result-artifact-writeout.md), [reader-facing reports](report-writing.md), or [authorized Issues](issue-finding-report.md) as appropriate. For a fix use [code cleanup](code-cleanup.md) and verify the original entrypoint.
