# Codex Routing

<!--
@dependency-start
contract agent-runtime
responsibility Owns task classification, skill and profile selection, and Codex-specific routing.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../task_catalog.yaml typed family and execution-route selection
@dependency-end
-->

## Runtime Profile And Risk Selection

Identify the requested outputs, read and write authority and relevant execution
environment. Use the project's own commands for its product. For AgentCanon,
see [execution boundaries](ROOT_EXECUTION.md).

## Task Classification

Match all requested outcomes to [task families](../task_catalog.yaml) before
dividing the work. Distinguish conceptual advice, investigation and authorized
changes. Reconsider the selected route when evidence crosses the initial
boundary or fails to explain an outcome.

## Contract-Required Skill Set

Use [task routing](../skills/task-routing.md) to interpret the catalog and
dependencies. Add expertise as its contribution becomes necessary. Reuse
[the selected source](skills.md#skill-paths) and current evidence.

## 2. Workflow Selection

Use [orchestration](../skills/agent-orchestration.md) to coordinate independent
work and [subagents](CODEX_SUBAGENTS.md) for delegated responsibilities.
Keep the full goal visible in each handoff.

## 3. Placement

Use [code decomposition](../skills/code-decomposition.md) for implementation
boundaries and [artifact placement](ARTIFACT_PLACEMENT.md) for generated work.
