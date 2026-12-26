<!--
@dependency-start
contract skill
responsibility Documents Lean-first algorithm design before implementation.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/tools/formal_proof.md checker-backed formal proof workflow
upstream design ./algorithm-proof-exploration.md implementation-derived algorithm proof exploration
upstream design ./computational-optimization.md optimization contract for numerical algorithms
downstream design ../../.codex/personal/skills/lean-algorithm-design/SKILL.md Codex discovery shim
downstream design ./catalog.yaml public skill catalog entry
@dependency-end
-->

## Workflow
For Lean authoring, use the [official Lean skills](README.md#external-skill-installation-and-updates)
`lean-proof` and, for project setup, `lean-setup`.

Specify the domain, assumptions, target property and admissible failures.
Model the algorithm in Lean using the project's definitions and Mathlib.
Define state, transitions, invariants and stopping behavior independently
of the eventual implementation. Derive local lemmas and compose them into
the requested theorem.

Use [formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract) for checker evidence and
counterexample analysis. If a witness is admissible, reconsider the mechanism
using [algorithm exploration](algorithm-proof-exploration.md). Obtain agreement
for a change to the problem, domain or guarantee.

## Outputs

Return the Lean definitions, checked theorem, assumptions and remaining
obligations. For authorized implementation, map each operation to its code
owner and establish the implementation correspondence separately.
