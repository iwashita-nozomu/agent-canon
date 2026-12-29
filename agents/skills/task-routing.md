# task-routing
<!--
@dependency-start
contract skill
responsibility Selects guidance for the current decision as the task evolves.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/design/tool-skill-routing-refactor.md short tool and skill naming policy
upstream design ../../documents/design/responsibility-rationale.md routing-state rationale
upstream design ./agent-orchestration.md owns later Decision Sufficiency and write-safety policy
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns the native route selector
upstream design ./skill-dependencies.yaml owns typed skill prerequisites, successors, order, and parallel relations
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs derives typed route and invocation order
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs owns graph validation and projection
@dependency-end
-->

## Canonical output

`ACTIVE_SKILLS` and their prerequisites apply to the current decision.
Use `DEFERRED_SKILLS` when their conditions arise. `RELATED_SKILL_CANDIDATES`
lists options for questions that surface during the work.

## Operation

Inspect the [registered route](../../documents/tools/route.md) with
`agent-canon route "task"` when needed. Use `--mode repo-changing` for authorized changes.

## In-flight skill reads

Choose the next skill by what remains of the [goal](agent-orchestration.md#decision-order).
For example, a failed run may reveal a problem in the objective. Read the
[math guidance](computational-optimization.md#method-choice) and use the
derivation to decide whether another [run](experiment-lifecycle.md#method) would help.
