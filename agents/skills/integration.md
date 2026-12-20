# integration
<!--
@dependency-start
contract skill
responsibility Integrates a prepared local branch into its selected base and closes conflict/tree readback.
upstream design ../canonical/CODEX_WORKFLOW.md authorized branch and commit lifecycle
upstream design ../../documents/operations/BRANCH_SCOPE.md commit correctness and integration scope
upstream design ./worktree-health.md checkout health and cleanup readback
upstream design ./pr-processing.md GitHub Issue/PR publication boundary
downstream implementation ../../.codex/personal/skills/integration/SKILL.md runtime discovery shim
@dependency-end
-->

## Route

Confirm the source, base, [checkout state](worktree-health.md) and authorization.
Review the source diff and its validation, then use the repository's Git merge
policy. For dependent branches, integrate providers before consumers.

Resolve conflicts from both sides' intended behavior and callers. Preserve
user changes. Keep intentional deletions when older branches edit retired
files. Transfer any required behavior to the replacement and use `git rm`
for the retired path. Ask when the contracts demand incompatible results.

Compare additions, removals, renames, links and file types with the integrated
tree. Validate changed behavior and interactions introduced during resolution.
For remote publication and merge, follow [pr-processing](pr-processing.md).
