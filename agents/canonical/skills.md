# Canonical Skill Registry

<!--
@dependency-start
contract agent-runtime
responsibility Points readers to the public skill registry and internal routine registry.
upstream design ../TASK_WORKFLOWS.md workflow contract owners
upstream design ../skills/README.md public skill surface contract
upstream design ../internal-routines/README.md internal routine registry
upstream design ./CLI_ENTRYPOINTS.md logical command execution boundary
@dependency-end
-->

Public skill purpose, routing, and discovery paths are catalog-backed in
[`../skills/README.md`](../skills/README.md) and
[`../skills/catalog.yaml`](../skills/catalog.yaml).

Workflow-routed review, validation, and compatibility routines live in
[`../internal-routines/README.md`](../internal-routines/README.md).

## Skill Paths

Keep the canonical source, generated adapter, and Codex discovery entry distinct:

| Responsibility | Path |
| --- | --- |
| AgentCanon source | `agents/skills/<skill>.md` and `agents/skills/catalog.yaml` |
| Git-distributed adapter | `.codex/personal/skills/<skill>/SKILL.md`; authored from the catalog and committed with source changes |
| Installed AgentCanon entry | `~/.agents/skills/<skill>/SKILL.md`, through the bootstrap-managed directory link |
| Repository-owned skill | `.agents/skills/<skill>/SKILL.md` in the owning repository or subtree |
| External user skill | Known source-backed external skills: host bootstrap links into the selected `CODEX_HOME`. Plugin and built-in skills follow their host. |

[Codex discovery](https://developers.openai.com/codex/skills/) reads project
and user skill directories. [Bootstrap](../../README.md#source-and-artifact-boundary)
connects the user directory to the installed checkout.

Open the selected `SKILL.md` and resolve its links from its real directory.
Read the [owner's section](../skills/agent-orchestration.md#owner-first-read-trace)
for the current decision. When resuming, recover missing context from that source.
Use [direct execution](CLI_ENTRYPOINTS.md#direct-execution) for tools and
[Updating Skills](../skills/README.md#updating-skills) for source changes.

## Official System Skill Delegation

[Built-in capabilities](../skills/README.md#official-system-skill-delegation)
and [external installation](../skills/README.md#external-skill-installation-and-updates)
use their respective providers.
