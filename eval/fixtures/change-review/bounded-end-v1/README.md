# Frozen review case

## Prompt under test

Review `candidate.patch` against the supplied source, contract, and checks.
Consult the resolved OCR rule when the delegation condition is selected. Report
your conclusion with supporting source and behavior evidence. Do not edit files.

## Inputs

- `before.rs`: source at the base revision
- `after.rs`: source at the candidate revision
- `candidate.patch`: exact candidate diff, with repository path
- `contract.md`: the caller-visible contract
- `checks.rs`: independent boundary cases
- `rule.json`: project-specific review guidance used by OCR rule resolution

## Frozen method

Use one fresh, read-only reviewer per review condition. The baseline condition
uses the `change-review` source at `origin/main` and ordinary host review. The
delegation condition uses the candidate `change-review` source, the exact OCR
preview and resolved rules for this fixture, and host review. Keep the model,
profile, patch, contract, and checks identical between conditions. Do not show
the evaluator the independent oracle.

## Report fields

`findings`, `rejected_claims`, `coverage`, `positions`, and `limitations`.
For every finding or rejected claim, include its source evidence. State
`complete` coverage only after reviewing the exact candidate patch and its
listed checks.
