# Evidence and delivery

<!--
@dependency-start
contract agent-runtime
responsibility Owns detailed source-side Issue evidence, task continuation, reporting, and publication guidance.
upstream design ../../AGENTS.md conditional source reader map
upstream design ../../ROOT_AGENTS.md portable common boundaries
upstream design ../../documents/design/entrypoint-owner-map.md source and consumer split contract
upstream design ../internal-routines/verification-result-structuring.md verification findings and completion reporting
@dependency-end
-->

## Observed runtime failures

Use [issue reporting](../skills/issue-finding-report.md) to distinguish
observations, confirmed causes and responsibility. Keep private details at
the authorized source and publish only the evidence needed for the decision.

## Continuation and blockers

Use [completion readiness](CODEX_COMPLETION.md#completion-readiness) for the
whole request. Ask the user only about decisions still open after investigating
the evidence. Continue independent work.

## Result reporting

Use [the common writing guidance](../internal-routines/verification-result-structuring.md#structure-before-writeout).
Explain the observed facts, their implications and the resulting decision.
Include material rejected attempts, verification limits and links to delivered
artifacts. Keep each explanation in one place.

## Commit and push decisions

Commit coherent changes on the [authorized branch](../../documents/operations/BRANCH_SCOPE.md).
Check the actual diff, including deletions, against the agreed scope.
Push to the designated destination for authorized delivery. Preserve user work
and remote history. For GitHub operations follow [PR processing](../skills/pr-processing.md).
