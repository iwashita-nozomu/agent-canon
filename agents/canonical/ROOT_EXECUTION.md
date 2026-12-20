# Execution boundaries

<!--
@dependency-start
contract agent-runtime
responsibility Owns detailed source-side environment, checkout, cleanup, and team boundaries.
upstream design ../../AGENTS.md conditional source reader map
upstream design ../../ROOT_AGENTS.md portable common boundaries
upstream design ../../documents/design/entrypoint-owner-map.md source and consumer split contract
@dependency-end
-->

## Configured execution and bounded diagnosis

Use the project's normal execution path and the
[shared runtime](../skills/agent-canon-bootstrap.md) for AgentCanon tools.
Trace failures from the requested input to the operation responsible.
Change strategy when a method fails or leaves the result unverified.

## Checkout and dependency identity

Reuse the [checkout identity](../COMMUNICATION_PROTOCOL.md#checkout-identity-readback)
until the worktree or revision changes. Follow declared dependencies to the
actual source in use. For a consumer pin, adopt the published change through
[the dependency owner](../skills/dependency-module-change.md).

## Temporary checkout cleanup

Release task-owned checkouts through [worktree health](../skills/worktree-health.md)
after preserving changes and confirming that active work has moved on.

## Branch and storage owners

Follow [branch scope](../../documents/operations/BRANCH_SCOPE.md) and the
[artifact owner](ARTIFACT_PLACEMENT.md). Keep credentials and private evidence
in their authorized storage.

## Team ownership

Use [native collaboration](../COMMUNICATION_PROTOCOL.md#native-collaboration)
for delegated work. Preserve explicit authority, reader boundaries and
unrelated user changes.
