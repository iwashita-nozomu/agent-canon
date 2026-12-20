<!--
@dependency-start
contract reference
responsibility Retired parent integration documentation redirect.
upstream design ../runtime/bootstrap-runtime.md current shared runtime boundary
upstream implementation ../../bootstrap.sh current host lifecycle entrypoint
@dependency-end
-->

# Retired: parent repository integration guide

旧 submodule・root projection 方式は廃止。現行は [親レポ導入](../contracts/derived-repo-bootstrap-runbook.md)、
[共用 runtime](../runtime/bootstrap-runtime.md)、[AgentCanon の更新](../../agents/skills/agent-canon-update.md)。
親の製品コード・Docker・テスト・CI・GPU は親が所有し、AgentCanon の source/test/eval は mount しません。
