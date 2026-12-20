# environment-maintenance
<!--
@dependency-start
contract skill
responsibility Owns the expected Dockerfile-to-image-to-test structure for repository environments.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
upstream design ./gpu-execution.md ordinary GPU Docker execution and optional admission boundary
downstream implementation ./dependency-design.md dependency placement under the expected structure
downstream implementation ./environment-cleanup.md environment cleanup route
downstream implementation ./devcontainer-exec.md targeted running-container execution boundary
@dependency-end
-->

## Method

project 設定・build target・runtime wiring・CI から対象コマンドと[依存の所有側](dependency-design.md)をたどり、利用側を整えます。検証は project runner、AgentCanon のツールは [bootstrap](agent-canon-bootstrap.md)。

通常入口で確認して得た根拠を再利用します。失敗原因の判別や別性質の確認に必要な場合だけプローブを追加し、設定・build・runtime の結果を区別します。前提修正後は元の作業へ戻ります。依存の退役は [環境整理](environment-cleanup.md)。
