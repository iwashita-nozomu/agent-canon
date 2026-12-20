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

Identify all requested decisions and the evidence needed for each. Reuse
current findings and run the appropriate tool on the affected scope.
Check the actual inputs, environment, exit status and output coverage.
Trace reported symptoms through [dependency analysis](dependency-analysis.md#method)
before assigning a cause.

## Finding Packet

Connect each actionable finding to its source location, reachable effect and
violated requirement. Combine symptoms with the same cause. Distinguish
confirmed findings, limited coverage and tool failures. Preserve independent
exit codes for a batch.

Use [result writeout](result-artifact-writeout.md) for retained evidence,
[report writing](report-writing.md) for reader-facing reports and
[issue reporting](issue-finding-report.md) for authorized GitHub updates.
For implementation changes use [code cleanup](code-cleanup.md) and verify
the resulting behavior through the same entry point.
