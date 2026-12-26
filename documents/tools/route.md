<!--
@dependency-start
contract reference
responsibility Documents route tool usage.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns the native route selector
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns explicit capability selection
upstream design ../../agents/skills/code-visualization.md owns visualization selection and native renderer delegation
upstream design ../design/tool-skill-routing-refactor.md defines short naming policy
upstream design ../../agents/skills/refactor-loop.md defines repo-refactor and personal runtime routing boundary
@dependency-end
-->

# `agent-canon route`

Use `--name` to look up a skill, area or alias and `--list` to see the areas.
`--area` returns the selected action and available commands. The caller owns execution.
Pass task text directly, through `--prompt`, or with `--prompt-file PATH` or `--prompt-stdin`.
An explicit `$skill-id` selects that skill.

```bash
tools/bin/agent-canon route --name git-workflow
tools/bin/agent-canon route '$change-review' --format json
```

Text output is machine-readable and compact:

```text
ROUTE=task-routing
AREA=checks
TOOL=tools/bin/agent-canon route
SKILL=task-routing
NEXT_ACTION=select_checks_for_changed_behavior
COMMANDS=
```

Use the [validation policy](../runtime/runtime-profiles-and-check-matrix.md)
to choose checks for the changed guarantee. CI owns the routine build and
Markdown checks; no separate selector is needed.

Prompt skill routing is owned by the native route
`tools/bin/agent-canon route --prompt`. It returns the full selected `SKILLS` list plus
`ACTIVE_SKILLS` for the current stage and `DEFERRED_SKILLS` for dynamic wave
triggers. Related Skill candidates are not automatic reads; when matching evidence appears, selected prerequisites expand in catalog order. In read-only diagnosis, inspect a suggested `dependency-analysis` before using it. Read-only delegation does not load the editing route.

Use default `--mode routing-only` for inspection/selection and `repo-changing` only for an authorized edit. Prompt text never grants write authority. Schema `agent_canon.route.skill_route.v1` reports selected/staged/related Skills and evidence. Visualization is owned by `code-visualization` when selected and by the chosen renderer's CLI/API, not a ToolCall side channel.

## Execution closeout routing

Established topology/owner facts are JSON supplied as `--execution-context`, or `-` for stdin. Owner: `agents/task_catalog.yaml#execution_route_policy`.

```bash
tools/bin/agent-canon route --area closeout --format json \
  --execution-context '{"roots":1,"owners":1,"writers":1,"scope_resolved":true,"contract_resolved":true,"validation":"git diff --check","coordination":[]}'
```

Positive root/owner/writer counts, resolved scope/contract and named validation are required. Multiple work units or observed dependency, collision, publication or resumption needs use coordinated collaboration; a PR, risk or file count alone does not. Missing facts ask for selection, not a new checker or consent. Bounded output gives route and next action, not shell closeout or inactive gate records. Both project `execution_route`, `next_action`, `commands`, `selected_validation` and `verification_status`.

`validation_status`: `pending` (default), `pass`, `failed`, `unavailable` (shown as `need verification`). Do not turn failure into pass/gap. Actual exact diff, checks, integration, publication and Issue evidence belong to [completion](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness).

## Explicit capability routing

```bash
tools/bin/agent-canon route --capability oop_type_design --format json
```

Use `--capability` with an exact catalog ID. The optional flags select the catalog
root (`--root`), mode (`routing-only` or `repo-changing`) and format (`text`, `json` or
`markdown`). An unknown ID or a competing selector returns exit code 2.

`agent_canon.route.capability_route.v1` field order: `schema`, `route`, `mode`, `status`, `error_code`, `capability_ids`, `matches`, `skills`, `active_skills`, `deferred_skills`, `related_skill_candidates`, `related_skills`, `reasons`, `evidence`. All formats preserve fields/order. Pass is exit 0; failure reports stable error and empty inapplicable fields. Candidates are evidence only; selected renderer owns input/output checks.

Only an explicit Skill/capability activates `$test-design`; its owner confirms an unresolved oracle/specification/regression/failure-mode risk and known implementation owner. Refactor/structure aliases and personal Codex boundary questions use `$refactor-loop`; add no duplicate public Skill unless that route was considered and exact name lookup is unknown. Route ToolCall/SkillCall/routing-miss or coverage investigation to `$agent-log-analysis` before prompt/hook/Skill/workflow edits.
