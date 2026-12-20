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

Use [agent orchestration](agent-orchestration.md#decision-order) for the
whole request. Check [native route output](../../documents/tools/route.md)
against every requested outcome. `$skill-name` identifies an explicit request.
For ordinary requests, select capabilities from the work itself.

`ACTIVE_SKILLS` identifies current work. Apply `required_prerequisites`
with their owner. Activate `DEFERRED_SKILLS` when their conditions hold.
`RELATED_SKILL_CANDIDATES` and `routing_candidates` describe possible links.

## Operation

Use `tools/bin/agent-canon route --prompt ... --mode routing-only` for
inspection or `--mode repo-changing` for authorized changes.
Prefer the configured [task skill set](README.md#task-skill-sets).

## In-flight skill reads

Revisit the route when new evidence changes a decision or reveals a missing
responsibility. Use the [registered source](agent-orchestration.md#owner-first-read-trace).
Pass tool findings to [reporting](tool-finding-report.md), log evidence to
[analysis](agent-log-analysis.md) and authorized Issues to
[issue reporting](issue-finding-report.md). Resume the original operation
with the resulting evidence.
