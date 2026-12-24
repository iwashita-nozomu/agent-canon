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

AgentCanon source only. For `.github/`, apply [local instructions](.github/AGENTS.md) if not loaded.

## Runtime Owner Map

- Git changes: apply [branch scope](documents/operations/BRANCH_SCOPE.md) before start/resume/publication/integration/deletion. Use an Issue-qualified branch.
- Skills: select [empirical revision](agents/skills/empirical-prompt-tuning.md) or [delivery](agents/skills/agent-canon-update.md).
- Reports only: [report-writing](agents/skills/report-writing.md). Math claims: [assumptions and implication](agents/skills/computational-optimization.md#mathematical-fidelity).
- Failure: [locate the responsible operation](agents/skills/dependency-analysis.md#method). Tests: keep [the independent oracle](documents/conventions/coding-conventions-testing.md#3-unit-test-contract).
- AgentCanon tools: [shell or Rust; preserve command contracts](documents/design/rust-agent-tool-migration.md).
- Unresolved owner: read only the matching [source map](agents/canonical/SOURCE_ROUTING.md) row.
