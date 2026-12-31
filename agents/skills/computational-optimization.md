# computational-optimization

<!--
@dependency-start
contract skill
responsibility Documents computational optimization workflow for numerical algorithms.
upstream design ../canonical/skills.md skill canon registry
upstream design research-workflow.md research-backed change boundary
upstream design literature-survey.md primary-source search and applicability
upstream design experiment-lifecycle.md experiment execution and rerun boundary
upstream design test-design.md adversarial test design boundary
upstream design ../../documents/design/semantic-responsibility-contract.md semantic obligation and verification-owner contract
downstream implementation ../../.codex/personal/skills/computational-optimization/SKILL.md Codex discovery shim
@dependency-end
-->

## Mathematical fidelity

Identify the independent inputs and substitute definitions. Look for known structure. For example, [conditional expectation is a least-squares projection](https://web.stanford.edu/~montanar/TEACHING/Stat310B/NOTES/amir_notes.pdf#page=167). Use iterated expectation for nested information and residual orthogonality for squared-error comparisons. If a sum or expectation of nonnegative terms vanishes, examine each term on the support. Distinguish necessity from sufficiency and cite the result used.

Vary independent inputs and recompute dependent quantities. For instance, a permutation can preserve a total while changing individual values. Substitute the result into every premise and show the discrepancy in the claimed relation. If the constraints force agreement, use that fact in the proof. Justify natural exclusions independently and agree on new premises before changing the model. Give shared derivations once. Use [formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract) for checker-backed claims.

## Method choice

Return to the target quantity, its domain and the required guarantee. Use the definition, invariants or a [published method](literature-survey.md) whose assumptions hold here. Prefer the simplest representation that satisfies the property by construction. Derive why it works and what it simplifies in the full method.

## Loss changes

Trace the objective through the model, sampling and gradients. Locate the mismatch in that derivation. Show how the corrected expression follows from the objective, including the relevant indices, weights and normalization. Remove terms made redundant by the derivation. Use the existing model and training path.

## Core Method

Trace the relevant inputs, derivatives, updates and stopping or failure conditions.
Apply the [implementation guidance](../canonical/CODEX_IMPLEMENTATION.md#5-implementation) to the API and callers. Preserve ownership and memory safety. Verify through derivation or the existing independent oracle, not numerical checker programs (including temporary scripts).

## Before optional changes

For an optional change, identify the measured shortfall and its cause. Justify any extra term or guard by the property it preserves, its assumptions and its effect on the solution. Confirm changes to agreed mathematics, domain or acceptance criteria.

## Hyperparameter selection

Ground the start in equations, bounds, observed scale or a matched reference. Derive missing quantities or measure through [existing execution](experiment-lifecycle.md#method). Diagnose failure first; compare only on explicit request under specified conditions and duration.

## Remove unsupported stabilization

Trace clipping, epsilon, damping, fallbacks and added state to their effects on domain, values, derivatives and failures. Keep necessary regularization, safety checks and equivalent evaluations. Remove unsupported terms and exclusive helpers; verify valid inputs against the original oracle.

## Performance claims

Match workload, precision, initialization, stopping and success criteria. Report failures and variability with timing; use [experiment review](experiment-review.md) for practical significance.
