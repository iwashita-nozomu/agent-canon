<!--
@dependency-start
contract reference
responsibility Defines the standalone AgentCanon source update boundary.
upstream design ../../documents/runtime/bootstrap-runtime.md owns the explicit control/runtime lifecycle.
upstream design ../../agents/skills/agent-canon-update.md owns source branch and PR publication.
upstream implementation ../../bootstrap.sh owns installation, validation, and cleanup.
@dependency-end
-->

# AgentCanon update route

AgentCanon is one standalone source repository. A parent project uses an
ignored repository-topic checkout under `<anchor>/workspace/<topic>/agent-canon`,
using `git worktree add` for the same repository or `git clone` for another
repository, and consumes a merged
AgentCanon `main` revision through its own workflow. This route does not create
or update a vendor checkout, Git submodule, root projection, source symlink, or
copied policy surface.

## Source update

Follow [the update skill](../../agents/skills/agent-canon-update.md#change-route) with
a qualified AgentCanon Issue, one topic branch, focused owner checks and an
authorized PR. Preserve unrelated changes. Read back merged `main` before
recording parent adoption.

For parent migration, use the [source-free runbook](../contracts/derived-repo-bootstrap-runbook.md#migration-write-boundary).

## Runtime and publication boundaries

[Bootstrap](../runtime/bootstrap-runtime.md) distributes host tools and guidance;
projects own execution and resource cleanup.
Git and the standalone PR own source publication; the parent does not import
a pin or run a source synchronization wrapper.

## Evidence and closeout

Record the qualified Issue/PR, source branch, merged `main` commit, and focused
owner checks with the source change. Before parent adoption, read back the
merged source commit and tree in the parent repository, then run its own
selected validation. Runtime and archive results are reported only when used.
Keep generated evidence and build outputs outside source. The parent owner
cleans up project resources after readback.
