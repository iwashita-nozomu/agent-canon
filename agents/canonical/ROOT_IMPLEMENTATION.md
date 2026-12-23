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

Preserve agreed domain, outputs, resource bounds, failure semantics and memory safety; show stronger internal assumptions hold for every valid public input. Correct obsolete design when required; confirm changes to guarantees first.

## Machine-facing and streaming contracts

Honor caller channels, diagnostics, encoding, exit status, ordering, bounded memory and backpressure. Distinguish partial delivery from completion; handle cancellation and broken pipes at the transport boundary.

## Simplest complete implementation

Apply [engineering principles](../../documents/conventions/software-engineering-principles.md) across owner and callers. Reuse providers; validate once per trust boundary, then rely on types and upstream guarantees. Handle reachable required errors. Use [mathematical fidelity](../skills/computational-optimization.md#mathematical-fidelity) and [retention](../skills/retention.md) where relevant. Keep dependency constraints with their owner and justify new pins by compatibility, integrity or reproducibility.

## Public API additions

Show unmet caller need; choose the smallest adequate interface and keep setup/presentation with callers. Record durable tradeoffs at the design owner and use the [migration procedure](CODEX_IMPLEMENTATION.md#5-implementation) to update consumers and retire redundant paths.
