# Implementation decisions

<!--
@dependency-start
contract agent-runtime
responsibility Owns detailed source-side implementation and numerical decision guidance.
upstream design ../../AGENTS.md conditional source reader map
upstream design ../../ROOT_AGENTS.md portable common boundaries
upstream design ../../documents/design/entrypoint-owner-map.md source and consumer split contract
upstream design ../../documents/design/api-surface-traversal-policy.md traversal and API change rationale
upstream design ../../documents/conventions/software-engineering-principles.md maintained code-space objective, abstraction admission, and reuse feasibility decision owner
upstream design ../../documents/design/responsibility-cleanup.md replacement retirement and necessary consumer migration
upstream design ../../documents/operations/notes-lifecycle.md failed verification recording and reuse
upstream design ../../documents/notes/knowledge/unix-linux-philosophy.md optional primary-source rationale for machine-facing and streaming contract decisions
@dependency-end
-->

## Contract and valid domain

Preserve the agreed domain, outputs, resource limits, failure semantics and
memory safety. Trace any stronger internal assumption back to every valid
public input. Correct obsolete design choices when the required behavior
demands it. Confirm changes to agreed guarantees before implementing them.

## Machine-facing and streaming contracts

Follow the caller's protocol for result channels, diagnostics, encoding and
exit status. Preserve ordering, bounded memory, backpressure and the distinction
between partial delivery and completion. Handle cancellation and broken pipes
at the transport boundary.

## Simplest complete implementation

Use the [engineering principles](../../documents/conventions/software-engineering-principles.md)
to choose the simplest full solution across owner and callers. Reuse existing
providers. At each trust boundary, validate external input once and rely on
the resulting type and upstream guarantees. Add error handling for reachable
conditions with required behavior.

Use [mathematical fidelity](../skills/computational-optimization.md#mathematical-fidelity)
for numerical work and [retention](../skills/retention.md) for linked results.
Keep dependency constraints at their existing owner and justify new pins by
a concrete compatibility, integrity or reproducibility need.

## Public API additions

Demonstrate the unmet caller requirement and choose the smallest sufficient
interface. Keep environment setup and presentation at their callers.
Explain durable tradeoffs in the responsible design. Use the
[existing migration procedure](CODEX_IMPLEMENTATION.md#5-implementation)
to update consumers and retire redundant paths.
