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

Keep one invariant or atomic transition together. Group state with the owner
of its lifetime, synchronization, legal transitions and failure behavior.
Use immutable values for identifiers, validated inputs and results.
Define units, normalization, equality and serialization where they matter.

Use a class for an invariant, lifecycle or substitutable behavior. Derive an
interface from actual caller operations and the guarantees each replacement
must satisfy. Prefer existing functions and types for simple transformations.
Keep dependency wiring at the composition root.

## Boundary and composition contract

Parse untrusted input at the adapter. Establish the typed value's guarantees
once and rely on them internally. Preserve validation at each independent
trust boundary. Keep external effects with their responsible component.

Use the design or existing `oop_type_design_packet` to communicate changed
contracts, ownership, substitution and evidence. Use the project compiler,
[Python](python-review.md) or [C++](cpp-review.md) review and existing
[tests](test-design.md) for properties they establish.
