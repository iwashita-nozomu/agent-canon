<!--
@dependency-start
contract reference
responsibility Routes optional AgentCanon runtime setup and live-integration migration in a parent repository.
upstream design ./template-bootstrap.md owns ordinary source-free project startup
upstream design ../runtime/bootstrap-runtime.md owns the AgentCanon tool runtime
upstream design ../agent-canon/agent-canon-update-route.md owns source publication and readback
upstream implementation ../../bootstrap.sh owns lifecycle commands
@dependency-end
-->

# Parent project bootstrap runbook

Start a new project with its own README, `AGENTS.md`, and setup instructions
under the [Template Bootstrap contract](template-bootstrap.md). An ordinary
project does not need AgentCanon source or runtime. Project code and tests
remain with the project owner.

## Optional AgentCanon tool runtime

Use [Standalone Bootstrap](../runtime/bootstrap-runtime.md) for host-installed
skills, roles, and native tools. Project runners remain project-owned.

## Source and project boundaries

For AgentCanon source changes, use the
[standalone source update route](../agent-canon/agent-canon-update-route.md).
Do not restore a vendor checkout or submodule as part of ordinary project startup.

## Migration write boundary

An existing live integration is a separate migration. Follow the
[source-free migration scope](../../agents/skills/agent-canon-update.md#source-free-parent-migration)
and change only evidenced AgentCanon management edges. Preserve unrelated
project behavior and use each affected owner's validation.

## Failure triage

Use the bootstrap owner for runtime failures and the project owner for project
validation. Pending archive data stays in its external spool.
