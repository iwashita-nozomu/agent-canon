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

Derive the requested property under the full model's equations, admissible inputs and constraints; cite the result and distinguish necessity from sufficiency. Check each counterexample premise, building and fixing the input from an admissible reference if it must lie in a map's range. Independently justify any natural exclusion and repeat the argument; agree on new premises before changing the model. Give shared derivations once. Use [formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract) for checker-backed claims.

## Loss changes

Explain the current penalty, why it matters, and which terms change. Give the resulting indexed, weighted and normalized formula and derive its effect in the actual model. Use the existing model/training path when implementation is requested.

## Method choice

Derive the guarantee and weigh plausible methods under actual assumptions before coding. Cite and match [literature](literature-survey.md) to the domain; qualify conclusions that depend on open premises.

## Core Method

Trace inputs, derivatives, updates, stopping and failure. Apply the [implementation sequence](../canonical/CODEX_IMPLEMENTATION.md#5-implementation) to the owning API and callers; preserve ownership and memory safety. Verify through derivation or the existing independent oracle, not numerical checker programs (including temporary scripts).

## Before optional changes

Require a measured deficiency, supported cause and discriminating quantity. Correct proven specification errors directly; confirm changes to agreed mathematics, domain or acceptance criteria.

## Hyperparameter selection

Ground the start in equations, bounds, observed scale or a matched reference. Derive missing quantities or measure through [existing execution](experiment-lifecycle.md#method). Diagnose failure first; compare only on explicit request under specified conditions and duration.

## Remove unsupported stabilization

Trace clipping, epsilon, damping, fallbacks and added state to their effects on domain, values, derivatives and failures. Keep necessary regularization, safety checks and equivalent evaluations. Remove unsupported terms and exclusive helpers; verify valid inputs against the original oracle.

## Performance claims

Match workload, precision, initialization, stopping and success criteria. Report failures and variability with timing; use [experiment review](experiment-review.md) for practical significance.
