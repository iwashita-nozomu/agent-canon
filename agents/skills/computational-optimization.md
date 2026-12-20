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

State the property and check the governing equations, admissible inputs,
constraints and assumptions across the full model. Cite the result used and
derive the implication. Distinguish sufficiency from necessity. Give shared
derivations once.

Substitute a proposed counterexample into every premise. For an input required
to be in a map's range, construct it from an admissible reference and hold it
fixed. Check whether a natural condition justified by the wider problem
excludes the example. Trace that justification independently and repeat the
argument. State any additional premise and obtain agreement before changing
the model. Use [formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract) for checker-backed claims.

## Loss changes

Explain what the current loss penalizes, why this matters for the requested
property, and which terms to change or remove. Give the resulting formula with
indices, weights and normalization. Derive its effect under the actual model.
Implement it through the existing model and training path when requested.

## Method choice

Derive the required guarantee from the problem. Evaluate plausible methods
under those assumptions and identify the evidence that favors the selected
method before coding. Match [literature results](literature-survey.md) to
the actual domain and cite the source. State conditional conclusions where
applicability depends on an open premise.

## Core Method

Trace the mismatch from inputs through derivatives, updates, stopping rules
and failure handling. Apply the [implementation sequence](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)
to the responsible API and callers. Preserve ownership and memory safety.
Use derivation or the existing independent oracle for verification.
Numerical checker programs, including temporary scripts, are prohibited.

## Before optional changes

Tie optional mechanisms to a measured deficiency in the agreed method, a
supported cause and a quantity that can distinguish the proposed effect.
Correct proven specification errors directly. Confirm changes to the agreed
mathematics, domain or acceptance criteria with the user.

## Hyperparameter selection

Ground the initial setting in the equations, bounds, observed scale or a
documented setting under matching conditions. Derive missing quantities or
measure them through the [existing execution path](experiment-lifecycle.md#method).
Diagnose failure before adjustment. Propose and run comparisons only at the
user's explicit request, preserving the specified conditions and duration.

## Remove unsupported stabilization

Review each added correction, variable and parameter against the equations.
Check how clipping, epsilon, damping or fallback behavior affects the domain,
values, derivatives and failure semantics. Keep required regularization,
safety checks and equivalent evaluation. Remove unsupported terms and their
exclusive helpers. Verify affected valid inputs with the original oracle.

## Performance claims

Match workloads, precision, initialization, stopping and success criteria.
Report failures and variability alongside timing. Apply
[experiment review](experiment-review.md) to judge practical significance.
