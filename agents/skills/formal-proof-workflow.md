# formal-proof-workflow

<!--
@dependency-start
contract skill
responsibility Documents the natural-language to formal-proof workflow.
upstream design ../canonical/skills.md skill canon registry.
upstream design lean-algorithm-design.md Lean-first algorithm design workflow.
upstream design algorithm-proof-exploration.md proof-guided algorithm exploration workflow.
upstream design literature-survey.md source search and bibliography workflow.
upstream design research-workflow.md external research and implementation loop.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/lean_proof_env.rs creates Lean proof-search, theorem-search, and counterexample environments.
upstream design ../../documents/tools/lean_capability_matrix.md routes Lean/Mathlib/Aesop/Plausible/LeanSearchClient capabilities by proof-frontier shape.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_canonical_ir.rs extracts StableHLO-derived thin operational IR and backend traces.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_source_canonical_ir.rs extracts C++ source-canonical IR into thin operational IR.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/operational_ir_to_lean.rs renders thin operational IR into Lean evidence definitions.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_template_to_lean.rs fully expands C++ template roots into Lean evidence.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_ir_to_lean.rs lowers JIT-canonical IR into Lean evidence modules.
upstream design ../../references/agent-canon-technology-bibliography.md records proof-assistant references.
downstream implementation ../../.codex/personal/skills/formal-proof-workflow/SKILL.md exposes the skill to Codex.
upstream design code-visualization.md visualization selection and native renderer delegation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Core Method

State the theorem, domain, quantifiers, assumptions and trusted base.
Use [mathematical fidelity](computational-optimization.md#mathematical-fidelity)
to check the premises. For implementation claims, trace public inputs through
the selected source revision to the observable result. Derive intermediate
values and establish the correspondence between the model and executed path.

Use the project's [proof tool](../../documents/tools/formal_proof.md) to check
the declared target and dependencies. Inspect axioms, circular reasoning and
proof holes. Distinguish checked theorems from generated scaffolds, build
results and empirical agreement.

## Counterexamples

Verify the witness against the full system, including constraints imposed
by surrounding components. Identify a natural assumption from the governing
model that would rule it out. Justify that assumption independently, check
consistency and show how it affects the proof. Repeat for surviving witnesses.
Separate established conditions from proposed restrictions. A probability-zero
case still matters to a universal claim.

## Evidence Status

| Status | Meaning |
| --- | --- |
| `verified` | The declared target checks under the stated assumptions and trusted base. |
| `refuted` | A checked counterexample violates the target in its declared scope and is realizable in the intended setting. |
| `unprovable_under_assumptions` | A checked model satisfies the formal assumptions and falsifies the target, showing only that those assumptions do not entail it. |
| `unproven` | The target remains open; an unsuccessful or timed-out proof search is not a refutation. |
| `incomplete` | Required formalization, implementation link, checker, or execution environment failed or is not ready, so no checked mathematical result exists. |

Report the checked target, assumptions, relevant source revision, checker
result and remaining trusted boundary. Retry a failed tool through the
supported environment. Revisit open claims when another derivation or
admissible witness could settle them.
