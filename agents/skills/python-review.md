# python-review
<!--
@dependency-start
contract skill
responsibility Reviews Python changes for selected type, API, lint, test, readability, and OOP risks without freezing helper order.
upstream design ../canonical/skills.md skill canon registry
upstream design ./catalog.yaml public skill and capability projection
upstream design ./skill-dependencies.yaml prerequisite and reviewer order
upstream design ./agent-orchestration.md canonical validation trust boundary owner
upstream design ../../documents/conventions/DOCSTRING_GUIDE.md semantic Docstring contract and sparse Python projection
upstream design ../../documents/design/responsibility-rationale.md Python readability and OOP-review activation rationale
upstream design ../../documents/design/runtime-debugging.md conditional standard diagnostic selection
@dependency-end
-->

## Validation selection

Apply [change review](change-review.md) to the public API, types, state,
dependencies and failure behavior. Use the agreed commands and the relevant
project tools for type, lint, documentation and test evidence.

## Runtime debugging

Use the [existing interpreter and runner](../../documents/design/runtime-debugging.md#python-debugging)
for live frames or fatal signals. Trace an observed failure to its cause.

## Readability

Check replacement boundaries, ownership and side effects where they change.
Use [OOP diagnostics](oop-readability-check.md) for requested mechanical
evidence. Tie blocking findings to reachable regressions or a concrete
maintenance risk such as divergent logic or ambiguous ownership.
