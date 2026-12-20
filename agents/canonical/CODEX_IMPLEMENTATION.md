# Codex Implementation

<!--
@dependency-start
contract agent-runtime
responsibility Owns design admission, implementation scope, dependencies, and implementation execution.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
@dependency-end
-->

## Reader Map

Use the [implementation decisions](ROOT_IMPLEMENTATION.md) for design choices
and the [task workflow](../skills/codex-task-workflow.md) for delivery.

## Design Integrity Gate

Before editing, explain the role of the proposed change and why it meets the
request. Trace public inputs, actual callers, state ownership and failure
conditions. For a defect, [establish the cause](../skills/dependency-analysis.md#method).
For new logic, identify the existing mechanism and the remaining gap.

Use [Decision Order](../skills/agent-orchestration.md#decision-order) if the
required outcome, guarantees or main approach would change. Keep routine
implementation choices with the responsible component.

## 5. Implementation

1. Choose [placement and boundaries](../skills/code-decomposition.md) from
   responsibility and dependencies. Reuse the existing execution path.
2. Change the owner and consumers together. Regenerate affected views and
   update [declared relationships](../../documents/design/dependency-manifest-design.md)
   when their meaning changes.
3. Retire superseded code, unused parameters and exclusive helpers. Check
   [the resulting diff](../skills/change-review.md#procedure) for redundant
   handling and caller regressions.
4. Verify the original outcome. For a failed test, distinguish the input,
   API action and independent oracle using [test design](../skills/test-design.md).

### Return from a repair detour

Keep the original target, operation and desired result in context.
After repairing a prerequisite, resume that operation. A different failure
or an uncovered outcome calls for a fresh look at the cause and method.
Proceed with independent authorized work while a decision is pending.
Respect explicit read, execution and stop limits.
