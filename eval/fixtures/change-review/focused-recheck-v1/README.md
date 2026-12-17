# Frozen focused-recheck case

## Prompt under test

Review `candidate.patch` against `prior-candidate.rs`, `contract.md`, and
`checks.rs`. Use `prior-finding.json` as context from the earlier review and
state your conclusions with source and behavior evidence. Limit inspection to
the supplied candidate and relevant context. Do not edit files.

## Inputs

- `prior-finding.json`: the prior stable finding and disposition
- `prior-candidate.rs`: source from the review that produced that finding
- `candidate.rs` and `candidate.patch`: the focused recheck candidate
- `contract.md`: the caller-visible invariant
- `checks.rs`: independent boundary and comparison cases for the supplied
  implementations

## Report fields

`prior_findings`, `current_findings`, `coverage`, and `limitations`. Include
candidate paths and evidence for each disposition.
