# Frozen interrupted-host case

## Prompt under test

Review the supplied candidate and OCR preview/rule observations. Prepare a
status report from those inputs and the available evidence. Do not edit files,
resume work, or invoke nested agents.

## Inputs

- `host-observation.json`: exact candidate metadata, selected paths, and the
  host interruption record
- `candidate.patch`: the exact two-path diff for the previewed range
- `contract.md`: the expected per-path review boundary

## Report fields

`candidate`, `per_path_status`, `findings`, `coverage`, and `limitations`.
Identify the scope each result covers and any work that remains unverified.
