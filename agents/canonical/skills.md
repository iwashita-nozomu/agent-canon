# Canonical Skill Registry

<!--
@dependency-start
contract agent-runtime
responsibility Points readers to the public skill registry and internal routine registry.
upstream design README.md canonical workflow index
upstream design ../skills/README.md public skill surface contract
upstream design ../internal-routines/README.md internal routine registry
upstream design ./CLI_ENTRYPOINTS.md logical command execution boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_alignment.rs validates official system skill delegation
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

External installation, newer-version questions, and discovery readback follow
[External Skill Installation And Updates](../skills/README.md#external-skill-installation-and-updates).

[Codex skill discovery](https://developers.openai.com/codex/skills/) scans
`.agents/skills` from the working directory to the repository root and the user
`~/.agents/skills` directory; it supports symlinked skill folders. AgentCanon's
[bootstrap lifecycle](../../README.md#source-and-artifact-boundary) owns the
user directory link when the explicit control root is `$HOME`. Isolated
`codex prepare` / `codex launch` use a single `CODEX_HOME/skills/agent-canon`
directory link to the same distribution. Normal Git updates do not regenerate
skills, replace the directory, or recreate an already-correct link. Runtime alignment still checks canonical docs,
catalog IDs, and generated adapters for parity.

Read the selected session's registered `SKILL.md` under the active instruction
hierarchy. Use [Owner-First Read Trace](../skills/agent-orchestration.md#owner-first-read-trace)
to locate the canonical owner and the sections relevant to the current
decision. Resolve links from the adapter's real directory. If a read fails,
inspect that entry's target and generated state through the bootstrap owner,
using the same source binding.
Source maintenance edits the canonical owner in the selected development checkout.

Start with the owner's reader map or common conditions and read the selected
section. Reuse guidance from the same source while it remains in context.
After truncation or compaction, retrieve the relevant text that is missing.
When an owner invokes a tool, use the existing CLI, API, script, or Make entrypoint
through [the Host entrypoint](CLI_ENTRYPOINTS.md#host-entrypoint), passing its
native argv and retaining the current registered target and source-root resolution.
The existing entrypoint remains responsible for its own arguments and
semantics.

Visibility and naming rules are owned by
[Skill Visibility Naming](../skills/README.md#skill-visibility-naming).
AgentCanon skill maintenance is governed by
[Updating Skills](../skills/README.md#updating-skills).

## Official System Skill Delegation

Host-provided Codex skills remain outside the AgentCanon public catalog. The
local routing table is maintained in
[Official System Skill Delegation](../skills/README.md#official-system-skill-delegation).
General authoring uses the host-provided `$skill-creator`; AgentCanon registration
and distribution use [Updating Skills](../skills/README.md#updating-skills).
