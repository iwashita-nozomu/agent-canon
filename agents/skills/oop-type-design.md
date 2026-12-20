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

# oop-type-design

## Reader path and boundary

Select this pre-implementation owner with `tools/bin/agent-canon route --capability oop_type_design`: owner `pre_implementation_oop_type_design`, phase `pre_implementation_design`. Keywords and downstream OOP/Python/C++ review do not activate it.

Use [design correspondence](../internal-routines/design-implementation-correspondence.md) for constituent invariants, failures, and selected clause/fingerprint records. For Docstring projections, cite the responsibility region, semantic relation and anchor from [DOCSTRING_GUIDE](../../documents/conventions/DOCSTRING_GUIDE.md); do not copy its clauses or impose fixed sections. Language reviewers and the docs steward retain their own downstream paths.

## Purpose

Produce one language-neutral `oop_type_design_packet` under [the contract and valid-domain rule](../canonical/ROOT_IMPLEMENTATION.md#contract-and-valid-domain). Select interfaces, values, aggregates, constructors and state transitions only where needed. This is design, not implementation, review, test-first or evaluation.

## Required output

Produce one `oop_type_design_packet` for the selected design decision. The
concerns below are available records, not a required stage order. Include the
ones that affect the requested boundary and omit unaffected sections rather than
filling them with placeholders. Preserve fields required by the active design
packet schema; do not add a second packet or schema.

- `Scope`: user request clauses, public behavior/schema impact, and owner boundary.
- `Reuse Survey`: existing functions, values, dataclasses, aggregates, Protocols,
  interfaces, factories, adapters, checkers, docs, and tests with path and symbol.
- `Responsibility Map`: component, subject, reason, replaceable unit, owned state,
  effects, and collaborators.
- `Semantic Responsibility Contract`: semantic deltas, one implementation action per
  delta, obligations, primary verification owners, supporting properties/roles, and
  hard-edge closure. Use the run-local instance referenced by the active design packet.
- `Type Contract`: abstract roles, minimal Protocol/interface methods and typed
  signatures, type parameters, value-object fields, aggregate root, constructor or
  factory API, and error type.
- `Invariant Ledger`: constructor, field, and aggregate invariants; legal and
  illegal transitions; ownership/lifetime; and failure semantics.
- `Composition Map`: composition root, dependency direction, injected contracts,
  concrete-construction and adapter boundaries, and forbidden reverse edges.
- `Boundary Contract Matrix`: API, serialization, external input, CLI/config, and
  I/O/effect raw forms, normalized types, owners, validation points, and failures.
- `Static Delegation`: existing owner tool, command, expected evidence, and why no
  runtime guard or test duplicates a statically decidable fact.
- `Implementation Trace`: responsibility/contract-to-target mapping, validation,
  and review gate. Record exact paths, symbols, names, and edit order when the
  contract, migration, or active packet schema requires them.
- `Open Decisions`: choices affecting the agreed outcome or method, boundary
  interface, valid domain, invariants, ownership, or required guarantee. Leave
  contract-preserving local names, layout, and order to implementation.

## Semantic Responsibility Contract

Before naming a class, aggregate, module, or file, create or reuse the run-local
semantic responsibility contract referenced by the active design packet. A delta has
one action from `reuse|extend|replace|introduce` and one or more obligations. Each
obligation has exactly one primary verification owner from the contract's owner kinds.
Supporting evidence is recorded only for a distinct property or role.

Close the following hard edges before describing semantic grouping:
`invariant`, `atomic_transition`, `transaction`, `lifecycle`, `effect`,
`consistency`, and `substitutability`. The grouping explains meaning and verification
ownership. It does not prescribe a class, module, file, directory, or function.

The semantic contract is allocated before implementation. An `existing_test` owner
records `contract_ref -> changed_mechanism_ref -> observable_assertion ->
decidable_oracle` and a `removal_witness`. `test_designer` is a post-implementation
route only for unresolved test-owned runtime risk after the owning mechanism is
established or repaired.

## Type, state, and responsibility rules

- Add a class only for a named invariant, owned mutable state, resource lifecycle,
  or a behavioral contract with multiple implementations that existing functions,
  values, or Protocols cannot express.
- Accept the smallest caller-facing Protocol/interface at a replacement boundary;
  do not add a one-implementation abstraction without substitution evidence.
- Prefer immutable value objects for identifiers, configuration, validated input,
  results, and events. Keep equality, normalization, units, and ranges in their
  constructor/factory contract.
- An aggregate owns its invariant and children. Cross-boundary operations are
  named legal state transitions; callers do not mutate children directly.
- Constructors/factories establish invariants, methods perform legal transitions,
  and adapters perform one raw-external-to-typed normalization.
- Policy depends on stable abstractions and typed values; details do not import
  policy. Composition roots create, connect, and order only.
- Group independently changeable, verifiable, owned, effectful, or substitutable
  meanings only after the hard-edge closure. Keep operations tied by one invariant
  or atomic transition together and preserve each independent owner. The semantic
  contract is the decision record; implementation shape follows the owning design,
  dependency direction, and validation route.

For each in-scope mutable state owner, record its named fields, constructor invariant,
factory, legal transitions with preconditions/postconditions/failures, and forbidden
transitions. For each value object, record typed immutable fields, one normalization
boundary, equality, serialization, and typed construction failure when those
contracts change. For each changed abstract role, record minimal operations,
associated values, substitution law, and forbidden concrete dependencies. Assign
each in-scope external effect and change reason to an owner before semantic grouping
is selected.

## Boundary and composition contract

Each changed or introduced boundary records its raw input, normalized typed form, owner, runtime validation,
serialization, failure, and static evidence. Public API, serialization,
external-input, and effect boundaries remain distinct. The external adapter may
parse and validate untrusted data once, construct a typed DTO/value object, and pass
it inward. Internal methods do not repeat guards already guaranteed by that type.

The composition root owns object creation, dependency wiring, and ordering only.
Domain invariants, policy decisions, repository queries, adapter parsing, lifecycle,
resource ownership, I/O, and boundary behavior remain delegated.

## Static delegation and test boundary

Use existing owners: BasedPyright for public Python types and `Any`, Ruff for lint, [C++ review](cpp-review.md) and [the build layout](../../documents/design/cpp-build-layout.md) for provider/consumer targets, and [OOP readability](oop-readability-check.md) for review signals. Run `bash tools/analysis/dependencies/run_repo_dependency_review.sh --report-dir <run-dir>/dependency-review` only if declared relations change the type decision; missing annotations do not block design. Select schema/algorithm checks only for paths they own.

Do not duplicate statically guaranteed facts as runtime guards or tests. A malformed external input may require one adapter guard and one boundary test. Select behavior tests only after implementation and only for unresolved invariant or failure risk.

## Design trace vocabulary

The packet is derived from the `Abstract Design Frame`, the
`Implementation Source Packet`, the `Design Side-Effect Map`, and the
`Design-To-Implementation Trace`. These artifacts keep the responsibility model,
implementation source paths, reader-facing effects, and validation/review order
traceable from design to implementation. They do not grant this skill ownership
of compiler facts or parent-owned evaluation artifacts.

## Downstream handoff and evaluation boundary

The implementation trace points to exact paths, symbols, validation, and review
owners. `$oop-readability-check`, `$python-review`, and `$cpp-review` consume the
later implementation diff; they do not feed ownership backward into this skill.
When the active route selects T14, it uses a fresh read-only `gpt-5.4-mini`
evaluator. The evaluator reports observed status only; the parent owns raw bytes,
critical-pass, convergence, final completion, and graph artifacts.

The packet schema is `agent_canon.oop_type_design_packet.v1`. No new checker,
registry, task role, evaluator writer, or keyword route is introduced by this skill.
