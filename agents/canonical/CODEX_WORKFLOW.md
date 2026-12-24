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

Choose only the current phase; its owner holds the procedure.

- Start/resume or changed context: [intake](CODEX_INTAKE.md#1-intake).
- Unresolved: [task](CODEX_ROUTING.md#task-classification), [Skill](CODEX_ROUTING.md#contract-required-skill-set), [validation](CODEX_ROUTING.md#runtime-profile-and-risk-selection), or [placement](CODEX_ROUTING.md#3-placement).
- Requested coordination: [run context](CODEX_BOOTSTRAP.md#4-run-context); unidentified cause: [localize](../skills/dependency-analysis.md#method).
- Active [implementation](CODEX_IMPLEMENTATION.md#reader-map) or [closeout](CODEX_COMPLETION.md#reader-map).
- New evidence need: [selected context](CODEX_INTAKE.md#optional-context) and matching Skill branch; return to the active phase. Failure: [bounded diagnosis](ROOT_EXECUTION.md#configured-execution-and-bounded-diagnosis).
