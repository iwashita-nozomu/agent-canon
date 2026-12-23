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

Follow [GitHub connected work](../internal-routines/github-connected-work.md#use-and-boundary). For a queue establish all targets; check base, head, diff, and review state. Sequence dependent or conflicting branches and refresh them after each merge.

## Validation and repair

Check required jobs for the selected head and inspect failure logs and artifacts. [Trace the cause](dependency-analysis.md#method), repair the responsible branch and verify the new head. Separate runner outages, repository failures and local versus hosted evidence.

## Base integration and merge readiness

Follow [integration](integration.md) for base updates and conflicts. Check required reviews and checks on the final head. For an authorized merge supply the expected head; verify the merged tree and base. For a combined PR, verify all original heads and intended deletions before closing included PRs with the integration link.

## Publication boundary

Follow [target, authority and remote readback](../internal-routines/github-connected-work.md), [new Issues](issue-finding-report.md), [status updates](../internal-routines/github-status-lifecycle.md), and [AI disclosure](academic-writing.md#ai-assistance) in every Issue and PR. Confirm payload before writing and check remote state before retrying an ambiguous write.
