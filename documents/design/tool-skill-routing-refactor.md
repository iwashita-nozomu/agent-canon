<!--
@dependency-start
contract reference
responsibility Documents tool and skill routing refactor policy.
upstream design README.md AgentCanon documentation index
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs selects native short tool and skill routes
downstream design ../../agents/skills/task-routing.md public skill for route decisions
downstream design ../tools/route.md route tool reader documentation
@dependency-end
-->

# Tool And Skill Routing Refactor

The 500 tool-skillization candidates should not become 500 new public tools or
dozens of long `$skill-name` entries. Long names such as
`profile_surface_resolver.py`, `workflow_step_router.py`, and
`$runtime-capability-routing` describe internal mechanisms, not good operator
interfaces.

This policy was derived from the parent-repo audit artifact
`template_agent_canon_tool_skillization_500_candidates.md`; that source is run
evidence, not an AgentCanon product dependency.

## Naming Rule

Use short public names that describe the user action; do not ship candidate implementation names as new files. Keep existing compatibility aliases only where the native route owns them. Host system Skills (`openai-docs`, `skill-creator`, `skill-installer`, `imagegen`, `plugin-creator`) stay outside the public AgentCanon catalog. `test-design` needs explicit ID or capability and a known mechanism or unresolved behavior oracle.

## Canonical Short Surface

[Route command](../tools/route.md) owns `agent-canon route --area <area>` and its accepted areas. [Task routing](../../agents/skills/task-routing.md) owns when to use it; do not keep a second list of output candidates.

## Refactor Boundary

The command selects routes, not validation or repair. Existing specialized authorities remain owners. Its compact receipt reports `ROUTE`, `AREA`, `NEXT_ACTION`, `COMMANDS`, `EVIDENCE`.

## Ownership Layout

The native prompt route reads `agents/skills/catalog.yaml` (`skill_families[].routing`); changing routing metadata requires the runtime-alignment schema and relevant native route tests. `route --prompt <text> --mode routing-only` gives selected `SKILLS`, current `ACTIVE_SKILLS` and later `DEFERRED_SKILLS` plus observed matches, reasons and evidence. Do not mirror general Codex capabilities into the catalog.
