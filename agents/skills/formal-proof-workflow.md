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

## Purpose

Turn a mathematical claim, proof sketch, or implementation claim into a precise
target that a supported formal checker can establish, refute, or leave unresolved.
Natural-language reasoning, generated scaffolds, and unchecked theorem files are
inputs to this work; they are not proof evidence.

## Use When

- A mathematical or design claim needs checker-backed evidence.
- Existing formal results or libraries may discharge a claim or its lemmas.
- An implementation-derived claim needs a checked link from code behavior to a
  mathematical property.

## Core Method

1. State the requested conclusion and separate its assumptions, definitions,
   and theorem target. Keep the formal statement within the caller's intended
   scope; expose assumptions that affect the result.
2. Reuse available proofs, lemmas, libraries, checker environments, and data
   producers before adding a new mechanism. Use an existing native extension
   point when it covers the task; add new code only for a demonstrated gap.
   Do not duplicate an existing capability with another wrapper, dispatcher,
   runner, or schema.
3. Choose a proof tool and command that the caller's project actually supports.
   The listed Lean, Isabelle, Coq/Rocq, and SMT routes are options, not a claim
   that every tool is installed. [The formal proof tool guide](../../documents/tools/formal_proof.md)
   describes its planner as scaffold-only; read the
   [Lean capability matrix](../../documents/tools/lean_capability_matrix.md)
   only when Lean is selected.
4. If the claim is about an implementation, bind the theorem to the actual
   public inputs, selected implementation path, and observable output. Extract
   only the code path and equations needed to establish that link, using the
   existing route for the language and source form. Abstract mathematical
   claims do not require code extraction, IR, or a theorem graph. Do not treat
   an intermediate runtime value as an independent assumption when it must be
   derived from those public inputs and the selected path.
5. Check the target theorem, not just an intermediate lemma or generated file.
   Do not count a compile, generated IR, scaffold, search result, or graph edge
   as proof. A completed proof has no `sorry`, `admit`/`Admitted`, circular
   assumption, or equivalent hole; disclose the axioms and trust basis that
   remain in the checked result.

## Lean 4を選んだ場合

Leanコードを書く場合だけ、導入済みの公式証明スキル（`$lean:lean-proof`）を使います。
開発環境を準備する場合は公式セットアップスキル（`$lean:lean4-setup`）を使います。[公式スキルの導入手順](../../README.md#lean-4の公式スキル任意)を参照してください。
対象命題・仮定・実装との対応はこの手順が保持し、検査結果は依然としてプロジェクトの
Leanチェッカーから取得します。別の証明系ではこれらのスキルを読みません。

## Evidence Status

| Status | Meaning |
| --- | --- |
| `verified` | The declared target checks under the stated assumptions and trusted base. |
| `refuted` | A checked counterexample violates the target in its declared scope and is realizable in the intended setting. |
| `unprovable_under_assumptions` | A checked model satisfies the formal assumptions and falsifies the target, showing only that those assumptions do not entail it. |
| `unproven` | The target remains open; an unsuccessful or timed-out proof search is not a refutation. |
| `incomplete` | Required formalization, implementation link, checker, or execution environment failed or is not ready, so no checked mathematical result exists. |

Keep proof-tool failures separate from mathematical outcomes. A missing
toolchain, failed launch, unreadable artifact, or failed implementation
extraction leaves the work `incomplete` and belongs to that mechanism's owner.
A proof search that runs but returns no checked proof or model leaves the target
`unproven`. A model supports `unprovable_under_assumptions` only after a checker
confirms that it satisfies the assumptions and falsifies the formal target;
`refuted` also requires that the witness fits the full intended scope.

Route checker, extraction, build, and environment failures to the owner of the
failing mechanism.

### After a counterexample

Keep the witness for the formal statement and check whether it can occur in
the full setting of the intended claim. Values that are possible separately
may be incompatible together. Trace the witness through the applicable
definitions, relations between components, boundary conditions or allowed
histories. When realizability is open, investigate the missing link. Only a
violation compatible with the full setting refutes the intended claim.

If the abstraction admitted an impossible case, identify the missing relation
and justify it from the full setting. For a new modeling assumption, explain
why the subject of the study supports it and which failure mechanism it
excludes. Check that meaningful intended cases remain and verify the original
property under the strengthened premises. Repeat for each surviving witness.
Distinguish a guarantee derived for the intended domain from one conditional
on a proposed restriction. A probability-zero event can still be a witness
against a claim about every case.

### Model, extracted kernel, and implementation boundary example

For an authorization claim, state separately what is established at each
boundary:

- A model theorem establishes the property for the modeled requests, state,
  and permission relation under its named assumptions.
- An extracted Rust kernel establishes the selected kernel's property only
  when its proof artifact and source revision are current. A differential test
  against the original implementation is empirical agreement for its exercised
  inputs; it is not a proof of equivalence.
- HTTP, database, storage, and adapter code remain trusted or unproven unless
  their behavior is included in a checked model or linked by a checked theorem.
- The set of proved targets is formal-proof coverage. It is not source-code
  coverage and does not imply that every branch or operation has the property.

Report the theorem and assumptions, extracted path and revision, correspondence
evidence, and trusted boundary separately. A source change invalidates any
proof-to-source correspondence that no longer names the current revision;
checker failure, extraction failure, or a missing link leaves the claim
incomplete rather than refuted or safe. This distinction is illustrated by
[Nyxis's assumptions](https://github.com/NyxFoundation/nyxis/blob/main/ASSUMPTIONS.md)
and [h5i's verification coverage](https://github.com/h5i-dev/h5i-app-bench/blob/main/prove/docs/VERIFICATION.md);
neither establishes arbitrary application-wide safety.

## Boundaries And Related Skills

- If proving the claim requires choosing or changing an algorithm, use
  [`algorithm-proof-exploration`](algorithm-proof-exploration.md) to examine the
  algorithmic mechanism, then return the target and evidence here for checker-backed
  proof status.
- If an algorithm must be designed and proved before implementation, use
  [`lean-algorithm-design`](lean-algorithm-design.md) for that design contract.
- For an implementation-derived Python algorithm, the existing exploration route
  is JIT-canonical IR and its Lean lowering. The C++ importers are separate
  formal-evidence mechanisms; their existence does not imply that the same
  algorithm-exploration route supports C++.
- If an abstract proof needs external literature or source discovery, use
  [`literature-survey`](literature-survey.md) for that work.
- A proof or algorithm visualization may use [`code-visualization`](code-visualization.md)
  when useful. The visualization communicates selected native evidence; it does
  not establish proof status.

Proof work must not change production behavior, public API, or runtime inputs only
to make a theorem pass. If a checked mismatch indicates the algorithm itself must
change, return that evidence to its mathematical owner. Report the target,
assumptions, checker and result, relevant proof artifact, and unresolved limits;
include the implementation path only when the claim depends on it.

For explicitly selected structured RDF/OWL claims, the optional provider route
is documented in the [formal-proof CLI guide](../../documents/tools/formal_proof.md#optional-structured-rdfowl-provider).
Keep its positive certificate checks, rule assumptions, un-derived claims, and
read-only change previews within the limits of the selected rule table.
