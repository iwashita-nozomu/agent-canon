<!--
@dependency-start
contract reference
responsibility Retired parent module and Dev Container policy redirect.
upstream design ../runtime/bootstrap-runtime.md current standalone runtime boundary
upstream implementation ../../bootstrap.sh current host lifecycle entrypoint
@dependency-end
-->

# Retired: parent module and Dev Container policy

旧 submodule・root projection・親の `.devcontainer` への組込みは廃止。
現行は [親レポ導入](derived-repo-bootstrap-runbook.md)、
[AgentCanon の導入](../runtime/bootstrap-runtime.md)、[正本の更新](../../agents/skills/agent-canon-update.md)。
親の Docker・テストは親が所有し、AgentCanon module の初期化、テストの mount、
親の `.devcontainer` を AgentCanon の runtime fallback にする運用は行いません。
