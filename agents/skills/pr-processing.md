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

Use [the configured GitHub connection](../internal-routines/github-connected-work.md).
Identify each requested repository, Issue or PR and the authorized operation.
For a collection, establish the full set before choosing an order. Check each
base, head, diff and review state. Order by dependencies, shared files or
conflicts, refreshing affected branches after each merge.

## Validation and repair

Check the required jobs for the selected head. Read failing steps and artifacts,
[trace the cause](dependency-analysis.md#method), repair the responsible branch
and verify the updated head. Distinguish runner outages from failures in
repository steps. Report local and hosted results separately.

## Base integration and merge readiness

Use [integration](integration.md) to incorporate the current base and resolve
conflicts. Confirm required checks and reviews on the resulting head. For an
authorized merge, supply the expected head and verify the merged tree and base.
For a combined PR, check each original head and its intended deletions before
closing the included PRs with a link to the integration.

## Publication boundary

Confirm the repository, target, payload and authority before writing. After
an ambiguous response, check remote state before retrying. Verify the result
at the same repository-qualified target. Use [issue-finding-report](issue-finding-report.md)
for new Issues, [status and progress](../internal-routines/github-status-lifecycle.md)
for updates, and [AI Assistance](academic-writing.md#ai-assistance) for disclosure.
