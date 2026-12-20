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
Use [code decomposition](code-decomposition.md) to locate the responsibility
in the existing design. Describe the invariant, consumer and change that
justify a new boundary before choosing the implementation shape.

## Type, state, and responsibility rules

Apply the [existing type and ownership policy](../../documents/conventions/object-oriented-design.md).
Keep invariant, transition, lifetime and failure ownership together. Derive an interface
from actual caller needs and substitution guarantees; use values or functions if they suffice. Define units, normalization, equality and serialization when relevant.

## Boundary and composition contract

Parse untrusted input at the adapter, establish its typed guarantees, and validate independently at each trust boundary. Keep effects with their owner and dependency wiring at the composition root.
Record the changed contract and evidence in the design or existing `oop_type_design_packet`.
Use the compiler, [Python](python-review.md) or [C++](cpp-review.md) review, and [tests](test-design.md).
