# adaptive-improvement-loop
<!--
@dependency-start
contract skill
responsibility Documents adaptive-improvement-loop for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/responsibility-rationale.md existing-evidence reuse and validation-selection boundaries
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs current Codex token comparison
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/export_agent_loop_traces.rs read-only selected-run hook trace projection
@dependency-end
-->

## Procedure

Keep the full requested outcome and acceptance criteria in view. Compare
current behavior with the governing assumptions and prior results.
Investigate competing explanations and reuse the evidence that still applies.
For numerical changes, use [method choice](computational-optimization.md#method-choice)
before proposing adjustments.

Make each change independently interpretable. Use
[experiment selection](experiment-lifecycle.md#method) for new measurements.
Reassess the explanation when a result contradicts it or leaves the decision
open. Remove superseded changes as the solution evolves. Finish when the
requested outcome is established.

## Agent-path comparisons

Compare source revisions and actual execution records. Use
[matched evaluations](empirical-prompt-tuning.md#workflow) for behavioral
changes and [tokens](tokens.md) for whole-task cost. Record the decision
and supporting evidence with the existing results.
