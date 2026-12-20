# Codex Workflow

<!--
@dependency-start
contract agent-runtime
responsibility Routes to the active phase without loading inactive procedures.
upstream design ../../documents/design/entrypoint-owner-map.md reading boundary
downstream design ./CODEX_INTAKE.md intake and optional context selection
downstream design ./CODEX_ROUTING.md unresolved route selection
downstream design ./CODEX_BOOTSTRAP.md selected run bootstrap
downstream design ./CODEX_IMPLEMENTATION.md design and implementation
downstream design ./CODEX_COMPLETION.md validation and delivery
@dependency-end
-->

## Reader Map

Select the active phase; ROOT owns shared reading limits.

| When | Start with |
| --- | --- |
| Task intake or relevant checkout/context changed | [intake](CODEX_INTAKE.md#1-intake) |
| Family, Skill, validation profile or placement is unresolved | [Routing](CODEX_ROUTING.md) |
| The user requested coordination artifacts | [run context](CODEX_BOOTSTRAP.md#4-run-context) |
| A requested repair has no established causal code | [cause localization](../skills/dependency-analysis.md#method) |
| Design or implementation is active | [implementation reader map](CODEX_IMPLEMENTATION.md#reader-map) |
| Validation or closeout is due | [completion reader map](CODEX_COMPLETION.md#reader-map) |
| Additional context becomes necessary during the active phase | [context read conditions](CODEX_INTAKE.md#optional-context) and the active Skill's matching conditional link, then return to the interrupted phase |
| Execution or verification fails | [bounded diagnosis](ROOT_EXECUTION.md#configured-execution-and-bounded-diagnosis) using the tool's output |
