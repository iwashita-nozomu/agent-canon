# algorithm-proof-exploration

<!--
@dependency-start
contract skill
responsibility Documents theorem-driven algorithm exploration before final formal proof adoption.
upstream design lean-algorithm-design.md Lean-first algorithm design workflow.
upstream design ../../documents/tools/formal_proof.md checker-backed formal proof workflow.
upstream design computational-optimization.md numerical optimization contract workflow.
upstream design ../../documents/tools/lean_capability_matrix.md routes Lean/Mathlib/Aesop capabilities by frontier shape.
downstream implementation ../../.codex/personal/skills/algorithm-proof-exploration/SKILL.md exposes the skill to Codex.
@dependency-end
-->

## Core Method

求める保証を[元の定義から導き](computational-optimization.md#mathematical-fidelity)、どの仮定が効いているかを示します。手法と実装の差は[設計](computational-optimization.md#method-choice)に戻って解消します。

形式化には[Lean設計](lean-algorithm-design.md)と[証明の検証](../../documents/tools/formal_proof.md#proof-evidence-contract)を使います。
