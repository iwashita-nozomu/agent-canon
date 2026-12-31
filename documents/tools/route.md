<!--
@dependency-start
contract reference
responsibility Documents route tool usage.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs resolves task and capability routes
upstream design ../../agents/skills/code-visualization.md owns visualization selection and native renderer delegation
upstream design ../design/tool-skill-routing-refactor.md defines short naming policy
upstream design ../../agents/skills/refactor-loop.md defines repo-refactor and personal runtime routing boundary
@dependency-end
-->

# `agent-canon route`

Use `--name` for a skill, area or alias and `--list` for available areas.
`--area` returns the action and available commands. The caller controls execution.

```bash
agent-canon route --name git-workflow
agent-canon route '$change-review' --format json
agent-canon route --capability oop_type_design --format json
```

Task text can be positional or supplied via `--prompt`, `--prompt-file` or `--prompt-stdin`.
[Task routing](../../agents/skills/task-routing.md) explains the selected skills and related candidates.
The default mode is `routing-only`. Use `repo-changing` for authorized changes.

## Execution closeout routing

`--area closeout --execution-context` accepts JSON or `-` for standard input.
The [routing policy](../../agents/task_catalog.yaml) distinguishes an individual change
from work needing coordination. A validation command in the input stays data.
