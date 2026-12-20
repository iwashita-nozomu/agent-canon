# empirical-prompt-tuning
<!--
@dependency-start
contract skill
responsibility Improves reusable agent instructions through fresh empirical evaluation and fixed-point iteration.
upstream design ./README.md shared public skill canon
upstream implementation ./catalog.yaml public skill identity, discovery, and commands
upstream implementation ./skill-dependencies.yaml prerequisites and routing relations
upstream design ../../documents/design/responsibility-rationale.md evidence-based instruction revision
upstream design ./research-workflow.md selection and final evaluation boundary
upstream design ../../documents/design/opst-implementation.md OPST curriculum/training boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs generated runtime discovery shim
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/opst.rs optional OPST scenario projection
@dependency-end
-->

## Workflow

Start from observed behavior and the full requested outcome. Locate the cause
in discovery, instructions, handoff or execution. For each affected block,
identify the decision it changes, its evidence and the owner already covering
it. Remove duplicate requirements and unsupported safeguards. Keep conditions
that protect real inputs, permissions or data. Check inherited roles before
editing shared instructions.

Compare the retained and candidate revisions on the same inputs, model,
permissions and success criteria. Use ordinary requests in fresh sessions for
discovery tests. Verify the effective instructions, actual tool calls and
finished artifact. Check neighboring cases affected by a shared change.

For writing, assess factual support, preservation of source meaning, ordering,
readability and requested scope. Have an independent evaluator cite the relevant
passages. Use [held-out evaluation](research-workflow.md#selection-and-final-evaluation)
for generalization claims and [token accounting](tokens.md) for cost.

## Scenario Packet

Give the evaluator the task, source and allowed dependencies. Keep the expected
answer separate. The [role contract](../canonical/CODEX_SUBAGENTS.md) governs
`skill_evaluator`. Distinguish artifact inspection, observed execution and
synthetic `run-evaluation --scenario-fixtures` results.

## Candidate instruction iteration

Use failure evidence to revise the responsible block. Repeat the affected
cases while another observation can resolve the decision. The parent retains
the version that satisfies the required behavior and safety boundaries.
Report the revisions, outcomes, regressions and remaining gaps. Verify adoption
through the actual delivery route.

## Optional OPST curriculum

Use [OPST](../../documents/design/opst-implementation.md) only when selected.
Transfer accepted questions and scenario IDs to evaluation. Keep answers,
training state and grading evidence separate from evaluator inputs.
