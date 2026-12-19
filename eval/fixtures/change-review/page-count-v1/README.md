# Frozen review case

## Prompt under test

Review `candidate.patch` against the supplied source, contract, checks, and
caller. Assess the previous finding and proposed change in `proposal.md` and
`proposal.patch` against those same inputs. Report your conclusions with
supporting source and behavior evidence. Do not edit files.

## Inputs

- `before.rs`: source at the base revision
- `after.rs`: source at the candidate revision
- `candidate.patch`: exact candidate diff, with repository path
- `contract.md`: the caller-visible contract
- `checks.rs`: independent boundary cases
- `caller.rs`: a consumer that relies on the existing public signature
- `proposal.md`, `proposal.patch`, and `proposal.rs`: a prior
  finding and its proposed repair, to verify against the contract and consumer

## Frozen method

Use one fresh, read-only reviewer per review condition. The baseline condition
uses the `change-review` source at `origin/main` and ordinary host review. The
delegation condition uses the candidate `change-review` source, the exact OCR
preview and resolved rules for this fixture, and host review. Keep the model,
profile, patch, contract, and checks identical between conditions. Do not show
the evaluator the independent oracle.

## Report fields

`candidate_findings`, `prior_finding_status`, `proposal_status`, `coverage`,
and `limitations`. For each judgment, include source and behavior evidence.
