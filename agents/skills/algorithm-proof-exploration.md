# algorithm-proof-exploration

<!--
@dependency-start
contract skill
responsibility Documents theorem-driven algorithm exploration before final formal proof adoption.
upstream design lean-algorithm-design.md Lean-first algorithm design workflow.
upstream design ../../documents/tools/formal_proof.md checker-backed formal proof workflow.
upstream design computational-optimization.md numerical optimization contract workflow.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_canonical_ir.rs builds JIT-canonical IR.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/jit_ir_to_lean.rs lowers JIT-canonical IR into Lean evidence modules.
upstream design ../../documents/tools/lean_capability_matrix.md routes Lean/Mathlib/Aesop capabilities by frontier shape.
downstream implementation ../../.codex/personal/skills/algorithm-proof-exploration/SKILL.md exposes the skill to Codex.
@dependency-end
-->

## Core Method

Derive the required property and assumptions for the full algorithm.
Trace the update, invariants, stopping condition and observable result.
Identify which step prevents the guarantee and what evidence could settle it.
Distinguish an algorithmic defect from an incomplete proof or implementation
mismatch.

Use [method choice](computational-optimization.md#method-choice) to compare
the guarantees of plausible alternatives. Preserve the required domain,
failure behavior and public interface. Retire terms and state made redundant
by an authorized change.

Use [Lean design](lean-algorithm-design.md) for a model developed before
implementation. For existing code, connect the proof to the source revision
and public inputs. Verify the resulting claim through
[formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract).
