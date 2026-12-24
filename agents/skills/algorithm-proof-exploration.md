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

必要な保証と仮定を定め、更新・不変条件・終了条件・観測結果をたどって、未証明の箇所と必要な根拠を示します。機構の欠陥・証明不足・実装不一致を分け、[手法比較](computational-optimization.md#method-choice)で領域・失敗契約・公開APIを保ちます。採用前提に依存しなくなった項や状態は許可された変更として退役させます。

設計先行は [Lean設計](lean-algorithm-design.md)、既存コードは出典の revision と公開入力を証明へ結び、[証明の検証](../../documents/tools/formal_proof.md#proof-evidence-contract)へ進みます。
