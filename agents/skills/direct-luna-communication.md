# Direct Luna Communication
<!--
@dependency-start
contract skill
responsibility Owns bounded packet exchange and truthful handback for direct Luna subagents.
upstream design ./agent-orchestration.md selects the logical role, Skill set, execution profile, and authority.
upstream design ./subagent-bootstrap.md owns launch readiness and lifecycle handoff.
upstream design ../canonical/CODEX_SUBAGENTS.md owns capacity and logical-role lifecycle policy.
@dependency-end
-->

## Inputs

Use the [native handoff](subagent-bootstrap.md#launch-and-handoff).
Give Luna the assigned outcome, relevant sources, known reuse options and
remaining gap. Specify the logical role, selected skills, requested effort,
read and write limits, validation and expected result in the conversation.

## Continuation

Use [the existing child](subagent-bootstrap.md#reuse-and-parallel-work) for
compatible work and send what changed. If the user requires Luna, report
availability problems before changing models. The parent retains publication,
merge and release decisions.

## Output

Return the result, evidence and material limits. Use child-specific metadata
to identify the effective model and effort. Label requested settings as such
when runtime evidence is missing.
