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
[親レポ導入](derived-repo-bootstrap-runbook.md) と [共用 runtime](../runtime/bootstrap-runtime.md) を参照。
親で AgentCanon module を初期化したり tests を mount したり、親の `.devcontainer` を runtime fallback にしたりしません。
