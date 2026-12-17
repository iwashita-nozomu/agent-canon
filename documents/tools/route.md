<!--
@dependency-start
contract reference
responsibility Documents route tool usage.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns the native route selector
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs owns explicit capability selection
upstream design ../../agents/skills/code-visualization.md owns visualization selection and native renderer delegation
upstream design ../design/tool-skill-routing-refactor.md defines short naming policy
upstream design ../../agents/skills/structure-refactor.md defines repo-refactor and personal runtime routing boundary
downstream implementation ../../tests/agent_tools/test_route.py validates route behavior
@dependency-end
-->

# `agent-canon route`

`tools/bin/agent-canon route` is the short AgentCanon entrypoint for task routing decisions that
would otherwise become many long one-off tools. It maps long proposal names
such as `profile_surface_resolver.py` or `$runtime-capability-routing` to one
small command surface:

`--name` performs exact-name lookup. It resolves an area key, legacy alias, or
canonical public Skill ID and reports the canonical route; it does not classify
task prose or select a Skill for execution. For example, `profile_surface_resolver.py`
is an alias label for the `surface` area, not a Python command, while
`change-review` is a canonical Skill name. Use `--prompt` with task text or an
explicit `$skill-id` to select Skills. Prompt routing returns a skill decision
and preserves the caller's `--mode`; the prompt itself does not grant write
authority. Only `$skill-id` explicitly requests a public Skill. Plain name
mentions and declined requests remain inactive.

Explicit `--capability` selection delegates preflight and decision-making to
the native `agent-canon capability-route` command.

```bash
tools/bin/agent-canon route --area checks --changed README.md
tools/bin/agent-canon route --name profile_surface_resolver.py
tools/bin/agent-canon route --name change-review
tools/bin/agent-canon route --name repo_refactor_skill.py
tools/bin/agent-canon route --prompt '$change-review' --mode routing-only --format json
tools/bin/agent-canon route --prompt "fix skill routing with multi-agent evidence" --mode repo-changing --format json
tools/bin/agent-canon route --list --format markdown
```

Use `--list --format json` to inspect every area, alias, and command. `--area`
returns the command list for one area. The commands are data; the route does not
execute them. Run each command from the repository that owns its paths. Some
areas are decisions rather than commands: their command list is empty and the
`NEXT_ACTION` field names the decision owned by `task-routing`. Do not rerun
`route --area <same-area>` as the next command. The `skills` area uses
`--prompt <task>` for skill selection. Generic routes omit project-specific
Dockerfile and test-runner commands; follow the target project's test owner.

Remote read commands require explicit repository and object identifiers. Fill
`<owner>/<repo>` and the PR branch/number or issue number from the current task
before using them.

Text output is machine-readable and compact:

```text
ROUTE=task-routing
AREA=checks
TOOL=tools/bin/agent-canon route
SKILL=task-routing
NEXT_ACTION=run_selected_checks
COMMANDS=tools/bin/agent-canon classify-path-risk --paths-file <changed-paths-file> --format text
```

The checks area uses the native `classify-path-risk` selector. Supply a
newline-delimited changed-path file, or use that CLI's repeatable `--path`
option. The old `make check-matrix` target is no longer part of this route.

Prompt skill routing is owned by the native route
`tools/bin/agent-canon route --prompt`. It returns the full selected `SKILLS` list plus
`ACTIVE_SKILLS` for the current stage and `DEFERRED_SKILLS` for dynamic wave
triggers. It also returns `RELATED_SKILL_CANDIDATES` and `RELATED_SKILLS` from
the public skill catalog; use those as next-stage candidates after matching
evidence appears, not as extra initial reads.

Required prerequisites expand with the selected Skill. Routing candidates do
not expand automatically; consider them when task context establishes the
corresponding responsibility. For example, read-only delegation leaves the edit
workflow inactive, and environment inspection leaves dependency-layout design
as a candidate. Explicitly selected candidates retain the dependency map's
catalog order.

For a read-only failure investigation, the prompt classifier can suggest
`dependency-analysis` in `RELATED_SKILL_CANDIDATES`. The caller checks the
candidate against the task and reads its guidance before use.

The caller owns the typed mode. Pass `--mode routing-only` for observation or
skill selection and pass `--mode repo-changing` only when an edit is explicitly
authorized. If `--mode` is omitted, routing remains in the non-write
`routing-only` state; prompt vocabulary never widens that authority.

Prompt routing keeps schema `agent_canon.route.skill_route.v1` and returns the
selected skills, stage, related candidates, and native route evidence. Visualization
selection is handled by `code-visualization` when explicitly requested; routing
does not construct a private visualization ToolCall or adapter packet.

Executable renderer paths remain commands owned by their existing CLI/API
entrypoints. Prompt vocabulary does not widen write authority.

## Execution closeout routing

The execution route is owned by `agents/task_catalog.yaml#execution_route_policy`.
Pass already established owner/topology facts as JSON, or use `-` to read JSON
from stdin without creating an artifact:

```bash
tools/bin/agent-canon route --area closeout --format json \
  --execution-context '{"roots":1,"owners":1,"writers":1,"scope_resolved":true,"contract_resolved":true,"validation":"git diff --check","coordination":[]}'
```

Counts are positive integers. Scope and public-contract boundaries must be
resolved, and the selected validation oracle must be named. The `coordination`
list contains only observed `dependency`, `collision`, `publication`, or
`resumption` requirements between work units, not merely the presence of a PR.
Multiple roots, owners, or writers also select the
existing coordinated route. Missing facts are unresolved, not implicit consent
to either execution route. Risk and changed-file counts do not select this path.

For a bounded task, output identifies the selected route and next action, with
no shell closeout command or inactive gate records. Coordinated output identifies native collaboration as its next action. Both routes project `execution_route`, `next_action`,
`commands`, `selected_validation`, and `verification_status` from the current
route policy and established context. With no context, `--area closeout` asks for route
selection and does not advertise a nonexistent lightweight checker.

Optional `validation_status` is `pending` (default), `pass`, `failed`, or
`unavailable`. The last is reported as `need verification`; failed checks are
not converted to a verification gap or pass. Commands are returned as data,
never executed, and route selection is not proof of task completion. The
[completion owner](../../agents/canonical/CODEX_COMPLETION.md#completion-readiness)
retains exact-diff, validation, main-integration, publication, and Issue evidence.

## Explicit capability routing

Capability mode is the explicit, fail-closed route for a single catalog
capability. The success command is:

```bash
tools/bin/agent-canon route --capability oop_type_design --mode routing-only --format json
```

An unknown capability is also explicit and fail-closed:

```bash
tools/bin/agent-canon route --capability unknown_capability --mode routing-only --format json
```

This command returns exit status 2. Capability mode accepts one exact catalog
ID and performs no natural-language inference. It rejects conflicts with
prompt, request, purpose, task, prompt-file, request-file, query-file,
prompt-stdin, request-stdin, query-stdin, name, area, list, or changed input.

`--root` accepts a repository root and defaults to the current repository
catalog. `--mode` accepts `routing-only` or `repo-changing`; `--format` accepts
`text`, `json`, or `markdown`; and `--risk focused` is the only supported risk
input in capability mode. The default root is used when `--root` is omitted.

JSON uses schema `agent_canon.route.capability_route.v1` and preserves this key
order: `schema`, `route`, `mode`, `status`, `error_code`, `capability_ids`,
`matches`, `skills`, `active_skills`, `deferred_skills`,
`related_skill_candidates`, `related_skills`, `reasons`,
and `evidence`.

`status=pass` with exit 0 is success. `status=fail` with a stable `error_code`,
empty non-applicable fields, and exit 2 is fail-closed. Related-skill
candidates are evidence for a later owner route, not automatic activation.
Text and Markdown use the same fields and ordering as the capability schema.
Visualization selection and renderer execution remain downstream of routing;
native CLI/API input and final-output checks stay with the selected renderer.

`$test-design` is selected only by an explicit Skill ID or capability route.
The selected Skill owner evaluates the concrete unresolved oracle,
specification, regression, or failure-mode risk and confirms that the owning
implementation mechanism is already known before activation.

Repository-refactor and structure-review aliases such as
`repo_refactor_skill.py`, `repo/refactor`, and `structure-review`, plus personal
Codex runtime boundary prompts involving `~/.codex`, route to the `structure`
area and `$structure-refactor`. Do not add a parallel public repo-refactor or
structure-review skill unless `tools/bin/agent-canon route --name <candidate>` returns
`STATUS=unknown` after the structure route has been considered.

Routing miss, selection gap, ToolCall, SkillCall, or coverage prompts are
log-analysis tasks. `tools/bin/agent-canon route --prompt ... --mode routing-only --format json` should include
`$agent-log-analysis` for those requests so the agent reads compact runtime
dashboard evidence before editing prompt, hook, skill, or workflow surfaces.

Use this tool when a task needs a short answer to "which profile, check,
runtime, skill, or closeout path applies?" Use the specialized checker or
runner only after the native route points to it.
