<!--
@dependency-start
contract reference
responsibility Retired parent module and Dev Container policy redirect.
upstream design ../runtime/bootstrap-runtime.md current standalone runtime boundary
upstream implementation ../../bootstrap.sh current host lifecycle entrypoint
@dependency-end
-->

# Retired: parent module and Dev Container policy

旧 submodule・root projection・AgentCanon 所有の親 `.devcontainer` は復活させません。
親の Docker/test は親の責務です。[親の導入](derived-repo-bootstrap-runbook.md)、
[共用 runtime](../runtime/bootstrap-runtime.md)、[source 更新](../../agents/skills/agent-canon-update.md)
を直接参照してください。親で AgentCanon module を初期化したり tests を mount したり、
親の `.devcontainer` を tool runtime の fallback にしたりしません。
