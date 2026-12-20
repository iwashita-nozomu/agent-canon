# task-routing
<!--
@dependency-start
contract skill
responsibility Selects one canonical skill route plus evidence-backed deferred candidates without duplicate routing state sets.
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

Use [orchestration](agent-orchestration.md#decision-order) to identify the task and [native routing](../../documents/tools/route.md) if ownership is unclear. Apply `ACTIVE_SKILLS` and their `required_prerequisites`; activate `DEFERRED_SKILLS` only when warranted. `RELATED_SKILL_CANDIDATES` and `routing_candidates` are advisory.

## Operation

Use `tools/bin/agent-canon route --prompt ... --mode routing-only` for
inspection or `--mode repo-changing` for authorized changes.

## In-flight skill reads

Reroute only when evidence changes the decision or exposes a missing owner. Read the [registered source](agent-orchestration.md#owner-first-read-trace), send findings to [tool reporting](tool-finding-report.md), [log analysis](agent-log-analysis.md), or [authorized Issue reporting](issue-finding-report.md), and resume the original operation.
