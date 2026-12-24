# Request intent and continuing work

<!--
@dependency-start
contract design
responsibility Relates user questions, authorized edits, continuation and task-owned cleanup.
upstream design ../../ROOT_AGENTS.md user authority and safety boundaries
upstream design ../../agents/skills/agent-orchestration.md task routing
upstream design ../../agents/skills/codex-task-workflow.md implementation and validation
upstream design ../../agents/COMMUNICATION_PROTOCOL.md native handoff
upstream design ../../agents/canonical/CODEX_SUBAGENTS.md selected agent lifecycle
upstream design ../../agents/skills/dependency-module-change.md checkout cleanup
upstream design ../runtime/runtime-log-archive.md durable evidence publication
@dependency-end
-->

## Scope

The conversation holds outcome, scope, acceptance and continuation. Check source, prior agreement and actual Git state before asking. Ask before changing scope, expected result or major approach, continuing independent authorized work. A question steers current work unless it cancels or replaces it; an answer, checkpoint or handoff is not completion of outstanding work.

## Existing owners

Native Codex coordinates; the conversation and Git hold scope and evidence. [Orchestration](../../agents/skills/agent-orchestration.md) and [task workflow](../../agents/skills/codex-task-workflow.md) select roles and validation. Checkout/storage owners manage task resources while preserving unknown work; runtime/Eval owners keep selected evidence outside source.

## Related Document Closure

Use [design-to-diff review](../../agents/internal-routines/design-implementation-correspondence.md#related-document-closure)
when a selected design needs comparison with the implementation. Follow only
references needed for that decision. Mathematical and experiment artifacts retain
their domain contracts.

## Completion

Finish the agreed change and retire obsolete code/callers, validate the final unit, read back authorized publication and remove only task-owned temporary resources after use. Report evidence, pertinent rejected alternatives and limits; no separate task manifest, ledger or terminal gate.
