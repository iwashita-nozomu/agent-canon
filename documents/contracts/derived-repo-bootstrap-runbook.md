<!--
@dependency-start
contract reference
responsibility Documents the optional standalone AgentCanon tool runtime for a source-free parent repository.
upstream design ./template-bootstrap.md owns startup of the selected project template clone.
upstream design ../runtime/bootstrap-runtime.md owns the explicit AgentCanon runtime contract.
upstream design ../agent-canon/agent-canon-update-route.md owns source publication and readback.
upstream implementation ../../bootstrap.sh owns lifecycle commands.
@dependency-end
-->

# Parent project bootstrap runbook

For a newly cloned project, follow that checkout's `README.md`, `AGENTS.md`, and project-owned setup instructions as
specified by the [Template Bootstrap contract](template-bootstrap.md). This runbook covers the separate, optional
AgentCanon tool runtime and migration of an existing live integration. A normal project clone does not require AgentCanon
source, runtime, or lifecycle state. Project code and project tests remain owned by the parent repository.

## Optional AgentCanon tool runtime

Use the [shared Bootstrap lifecycle](../runtime/bootstrap-runtime.md#one-command-family)
only when the task needs AgentCanon tools. The authorized control root owns the
ignored `.runtime/` directory; caches, reports, evals and temporary files stay
outside source.

## Source and project boundaries

Use the [standalone source update route](../agent-canon/agent-canon-update-route.md)
for AgentCanon changes. Product implementation and validation remain with the
parent's own runner; do not restore a vendor checkout or submodule.

## Migration write boundary

Apply the [source-free migration scope](../../agents/skills/agent-canon-update.md#source-free-parent-migration):
remove only evidenced AgentCanon management edges and update affected descriptions.
Keep unrelated parent code, tests, CI, images, dependencies, privilege, mounts and
GPU behavior unchanged. In mixed files, edit the exact AgentCanon spans; change
other behavior only through its owner with authorization. Close with the changed
edges and evidence from the affected owners.

## Failure triage

Use Bootstrap diagnosis for runtime failure and parent validation for project
failure. Preserve any failing external archive spool and receipt; do not move
reports into source.
