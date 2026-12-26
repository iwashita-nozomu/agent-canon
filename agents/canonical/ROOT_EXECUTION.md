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

Use the project route or [AgentCanon runtime](../skills/agent-canon-bootstrap.md). Locate the failing operation from inputs/evidence; switch methods when stuck or unverified.

## Checkout and dependency identity

Reuse [checkout facts](../COMMUNICATION_PROTOCOL.md#checkout-identity-readback) until checkout/revision changes. Confirm actual dependencies and adopt published pins through [their owner](../skills/dependency-module-change.md).

## Temporary checkout cleanup

Use [checkout cleanup](../skills/git-workflow.md#片付け) after preserving work and confirming the checkout is idle.

## Branch and storage owners

Use [branch scope](../../documents/operations/BRANCH_SCOPE.md) and [artifact storage](ARTIFACT_PLACEMENT.md); keep credentials/private evidence within authorized storage.

## Team ownership

Use [native collaboration](../COMMUNICATION_PROTOCOL.md#native-collaboration); preserve authority, read boundaries and unrelated user changes.
