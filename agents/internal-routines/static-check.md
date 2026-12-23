# static-check
<!--
@dependency-start
contract agent-runtime
responsibility Documents static-check selection and read-only full-confidence execution for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../documents/runtime/bootstrap-runtime.md shared runtime and request-scoped project access boundary
@dependency-end
-->


## AgentCanon

CI builds the native tools and loads them through `--version` and the
provider's `runtime` entry point. Skill Markdown uses the
[formatting configuration](../../.markdownlint-cli2.jsonc).
