<!--
@dependency-start
contract reference
responsibility Summarizes Lean/Mathlib/Aesop/Plausible/LeanSearch capabilities for AgentCanon proof workflows.
upstream design README.md lists proof-tool documentation entrypoints.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/lean_proof_env.rs creates Lean proof-search, theorem-search, and counterexample environments.
upstream design ../../agents/skills/formal-proof-workflow.md routes checker-backed proof attempts.
upstream design ../../agents/skills/algorithm-proof-exploration.md routes algorithm-derived proof frontiers.
upstream design ../../references/agent-canon-technology-bibliography.md records adopted Lean sources.
downstream design ../../.codex/personal/skills/formal-proof-workflow/SKILL.md exposes the runtime Lean proof route.
@dependency-end
-->

# Lean Capability Matrix

This note is the AgentCanon routing guide for Lean-backed proof work.  It
answers a practical question: given a frontier node from an Algorithm Expansion
IR / Lemma Dependency Graph, which Lean feature should be tried before the
agent changes the algorithm, weakens the theorem, or returns a blocker?

The matrix is evidence for workflow design, not proof authority.  A claim is
verified only when the target Lean file checks without `sorry`, unchecked
axioms, or an equivalent proof escape hatch.

## Leanの選択と検証

証明の進め方・ゴール診断・補題検索は公式
[`lean-proof`](https://github.com/leanprover/skills/tree/main/skills/lean-proof)、
環境セットアップは必要に応じて公式
[`lean-setup`](https://github.com/leanprover/skills/tree/main/skills/lean-setup) を使います。
[導入手順](../../README.md#lean-4の公式スキル任意)を参照してください。

実装由来の命題は、生成されたコードの等式または明示した
`Problem + Config + ImplementedTrace` と結び付けます。証明候補は対象プロジェクトの
`lake env lean <file>` で検証し、形式化に必要な仮定と実装対応を別々に確認します。
探索の失敗やサンプルベースの反例候補だけで未証明・反証を取り違えません。
ローカルの候補探索・検査環境には既存の [AgentCanon検証入口](formal_proof.md) を使います。

## Optimization And Solver Mapping

For optimization and nested-solver convergence themes:

- Code equations from public solve/step/update functions and nested linear or
  nonlinear solver paths are IR facts first.  Lean should consume those facts
  through generated equation sections and correspondence checks.
- Solver-chain packaging, path-indexed certificates, and proof-status
  minimality are structural and should use `constructor`, `cases`, `exact`,
  `apply`, and `aesop` before hand-written proof plumbing.
- Floor and finite-prefix claims should use `omega` or `grind` when expressed
  over `Nat`/`Int`.
- Local decrease/recurrence is usually the first genuinely analytic frontier.
  Lean can
  check the algebraic shell with `ring_nf`, `linarith`, `nlinarith`, and
  monotonicity/positivity tactics after the problem-class lemmas provide the
  Taylor/Lipschitz/model bounds.  Lean cannot synthesize those analytic
  problem-class assumptions from implementation code alone.
- Backend FP32/IREE semantics remain external axioms unless the task is
  specifically to formalize the backend.

## Cleanup Rule

Delete or retire proof paths that:

- duplicate IR-generated equations in prose,
- keep old implementation symbols after IR regeneration,
- require assumptions not grounded in `Problem`, config, implemented trace,
  backend profile, or a formal-library theorem,
- are only weaker restatements of a more precise Lean-checked fragment.

Do not delete a path solely because it is hard; first classify it as verified,
refuted, unprovable under current assumptions, or replaced by a strictly
smaller named frontier.
