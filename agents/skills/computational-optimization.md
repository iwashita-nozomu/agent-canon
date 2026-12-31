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

Use known structure. For squared error, expand the difference around the [least-squares projection](https://web.stanford.edu/~montanar/TEACHING/Stat310B/NOTES/amir_notes.pdf#page=167). Orthogonality cancels the cross term. Cite the result used.

For a counterexample, vary independent inputs and derive the dependent quantities. Keep the full model valid. Use [formal proof](../../documents/tools/formal_proof.md#proof-evidence-contract) for checker-backed claims.

## Method choice

Use the simplest construction that establishes the requested property. Check that any [published method](literature-survey.md) applies.

## Loss changes

Derive the correction in the existing model and training path. Remove terms it makes redundant.

## Core Method

Prove mathematical claims by derivation. Do not write numerical checker programs. Use the [independent oracle](test-design.md) for [implementation behavior](../canonical/CODEX_IMPLEMENTATION.md#5-implementation).

## Before optional changes

Justify each extra term or guard by the property it preserves. Confirm changes to the agreed model or guarantees.

## Hyperparameter selection

Derive settings from the model or observed scale. Use [existing results](experiment-lifecycle.md#method) before measuring. Compare settings on explicit request.

## Remove unsupported stabilization

Identify corrections that alter the intended equation. Remove them and their unused helpers while preserving required regularization and safety.

## Performance claims

Use [comparable measurements](experiment-review.md) for the claimed effect.
