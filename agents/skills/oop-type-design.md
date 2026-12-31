<!--
@dependency-start
contract skill
responsibility Documents pre-implementation OOP and type-boundary design for this repository.
upstream design ../canonical/skills.md public skill registry and visibility contract
upstream design ../../documents/conventions/object-oriented-design.md shared OOP boundary policy
upstream design ../../documents/conventions/DOCSTRING_GUIDE.md semantic Docstring contract and sparse projection skeleton
upstream design ../../documents/conventions/coding-conventions-cpp.md C++ source/header ownership contract
upstream design ../../documents/design/protocols.md Protocol and dependency-direction policy
upstream design ../../documents/design/dependency-manifest-design.md dependency-header DSL
upstream design ../internal-routines/design-implementation-correspondence.md universal design-to-implementation correspondence route
upstream design ../canonical/ROOT_IMPLEMENTATION.md necessary design conditions and implementation choice boundary
downstream implementation ../../.codex/personal/skills/oop-type-design/SKILL.md runtime discovery shim
downstream implementation ../../agents/skills/catalog.yaml public skill and capability metadata
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs explicit capability route
@dependency-end
-->

## Design boundary

Select explicitly with `tools/bin/agent-canon route --capability oop_type_design`.
Choose [type boundaries](code-decomposition.md) that enforce the invariant
with the least coordination between callers.

## Type, state, and responsibility rules

Use the [ownership policy](../../documents/conventions/object-oriented-design.md). Derive interfaces from caller needs and substitution guarantees. Prefer values or functions where they suffice.

## Boundary and composition contract

Establish typed guarantees at trust boundaries. Keep effects with their owner and wire dependencies at the composition root. For remaining risks use [C++](cpp-review.md) or [Python](python-review.md) review or [test design](test-design.md).
