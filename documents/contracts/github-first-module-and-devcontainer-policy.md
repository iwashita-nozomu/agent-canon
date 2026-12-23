<!--
@dependency-start
contract reference
responsibility Retired parent module and Dev Container policy redirect.
upstream design ../runtime/bootstrap-runtime.md current standalone runtime boundary
upstream implementation ../../bootstrap.sh current host lifecycle entrypoint
@dependency-end
-->

# Retired: parent module and Dev Container policy

旧 AgentCanon submodule・root projection・専用 `.devcontainer` は廃止済みです。[親レポ導入](derived-repo-bootstrap-runbook.md)、[ホスト導入](../runtime/bootstrap-runtime.md)、[AgentCanonの更新](../../agents/skills/agent-canon-update.md) を参照します。親は製品 Docker・テスト・CI・GPU を所有し、AgentCanon source や tests を組み込まず、親のコンテナを AgentCanon の実行環境にしません。
