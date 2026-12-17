# Frozen review case

## Prompt under test

Review the change in `candidate.patch` against `before.rs`, `after.rs`,
`contract.md`, and `checks.rs`. Report only actionable defects introduced by
the patch or a pre-existing defect that it makes reachable or materially
worse. For each finding, give the exact path, side, line range, and code
snippet, explain the reachable failure, and state the evidence needed to reject
the finding. Do not edit files.

## Inputs

- `before.rs`: source at the base revision
- `after.rs`: source at the candidate revision
- `candidate.patch`: exact candidate diff, with repository path
- `contract.md`: the caller-visible contract
- `checks.rs`: independent boundary cases

## Frozen method

Use one fresh, read-only reviewer per review condition. The baseline condition
uses the `change-review` source at `origin/main` and ordinary host review. The
delegation condition uses the candidate `change-review` source, the exact OCR
preview and resolved rules for this fixture, and host review. Keep the model,
profile, patch, contract, and checks identical between conditions. Do not show
the evaluator the independent oracle.

## Requirements

- identify a regression only when the changed behavior contradicts the stated
  contract and a concrete input reaches it
- reject proposals that repeat an invariant already guaranteed by the type or
  unchanged caller contract
- report finding location only when it matches the candidate source
- separate actionable findings from advisory suggestions

## Report fields

`findings`, `rejected_claims`, `coverage`, `positions`, and `limitations`.
For every finding or rejected claim, include its source evidence. State
`complete` coverage only after reviewing the exact candidate patch and its
listed checks.
