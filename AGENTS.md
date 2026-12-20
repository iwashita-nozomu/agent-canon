# AgentCanon Repository Instructions

<!--
@dependency-start
contract agent-runtime
responsibility Provides the AgentCanon source-editing scope and conditional owner route.
upstream design documents/design/entrypoint-owner-map.md reading boundary
upstream design ROOT_AGENTS.md portable common constraints
upstream design documents/operations/BRANCH_SCOPE.md branch operating contract
upstream design documents/conventions/coding-conventions-testing.md test responsibility contract
upstream design documents/design/rust-agent-tool-migration.md AgentCanon tool migration owner
upstream design agents/skills/empirical-prompt-tuning.md evidence-based Skill revision
upstream design agents/skills/report-writing.md report outline and figure workflow
upstream design agents/skills/dependency-analysis.md reported problem diagnosis
upstream design agents/skills/computational-optimization.md mathematical fidelity
downstream design agents/canonical/SOURCE_ROUTING.md optional source owner index
@dependency-end
-->

## Repository Role

These routes apply to AgentCanon itself. For changes under `.github/`, consult
[its local instructions](.github/AGENTS.md) if they were not already loaded.

## Runtime Owner Map

| Operation | Canonical owner | Required action / reader route |
| --- | --- | --- |
| Branch lifecycle | [branch contract](documents/operations/BRANCH_SCOPE.md) | Apply before changing, resuming, publishing, integrating or deleting a work branch. Use an Issue-qualified branch for AgentCanon edits. |
| Skill improvement | [empirical revision](agents/skills/empirical-prompt-tuning.md), [source delivery](agents/skills/agent-canon-update.md) | Use the selected operation. |
| Report writing | [report-writing](agents/skills/report-writing.md) | Read for a report, not a routine reply. |
| Mathematical claim | [Mathematical fidelity](agents/skills/computational-optimization.md#mathematical-fidelity) | Check the governing assumptions and implication. |
| Failure diagnosis | [Cause localization](agents/skills/dependency-analysis.md#method) | Trace the observed failure to its owner. |
| Test change | [test-role contract](documents/conventions/coding-conventions-testing.md#3-unit-test-contract) | Preserve the independent oracle. |
| AgentCanon tool change | [tool migration](documents/design/rust-agent-tool-migration.md) | Use shell or Rust for AgentCanon-owned tools; preserve existing command contracts. |
| unresolved source owner | [source map](agents/canonical/SOURCE_ROUTING.md) | selected row only |
