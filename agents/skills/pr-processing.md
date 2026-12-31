# pr-processing

<!--
@dependency-start
contract skill
responsibility Processes authorized Issue and PR operations, using queue planning only for interacting candidates.
upstream design ../canonical/skills.md public Skill registry
upstream design ../internal-routines/github-connected-work.md current-session GitHub transport and PR readback
upstream design ../internal-routines/github-status-lifecycle.md conditional Issue status changes
upstream design ../internal-routines/verification-result-structuring.md verification findings and completion reporting
upstream design ./issue-finding-report.md Issue ownership and reorganization
upstream design ./agent-canon-update.md source PR and parent-pin route
upstream design ../../documents/conventions/coding-conventions-testing.md bug reproduction evidence
downstream design ../../.codex/personal/skills/pr-processing/SKILL.md runtime discovery adapter
@dependency-end
-->

## Work from the current connected session

Use the [connected repository](../internal-routines/github-connected-work.md#use-and-boundary). Keep the full requested queue in scope. Refresh dependent PRs after a merge.

## Validation and repair

Read CI at the selected head. [Trace failures](dependency-analysis.md#method) to the responsible operation and recheck the repair.

## Base integration and merge readiness

Follow [Git integration](git-workflow.md#統合) for base updates and conflicts. Check required reviews and checks on the final head. For an authorized merge supply the expected head; verify the merged tree and base. For a combined PR, verify all original heads and intended deletions before closing included PRs with the integration link.

## Publication boundary

Follow [target, authority and remote readback](../internal-routines/github-connected-work.md), [new Issues](issue-finding-report.md), [status updates](../internal-routines/github-status-lifecycle.md), and [AI disclosure](academic-writing.md#ai-assistance). Confirm payload before writing and check remote state before retrying an ambiguous write.
