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

# Tool and skill routing

Use a short public name for the user's action. [Task routing](../../agents/skills/task-routing.md)
links the request to a skill or tool and leaves execution with the caller.

The [catalog](../../agents/skills/catalog.yaml) describes each skill.
The [dependency map](../../agents/skills/skill-dependencies.yaml) distinguishes prerequisites from related candidates.
The [route command](../tools/route.md) exposes this information to users and automation.
