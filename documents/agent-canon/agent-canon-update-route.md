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

[Bootstrap](../runtime/bootstrap-runtime.md) owns the external tool runtime.
Git and the standalone PR own source publication; the parent does not import
a pin or run a source synchronization wrapper.

## Evidence and closeout

Use the [source publication handoff](source-publication-parent-handoff.md) for
branch, review and adoption evidence. Read-only inspection must leave source
unchanged. Lifecycle cleanup uses exact managed identities and must not remove
unrelated Docker or Codex resources.
