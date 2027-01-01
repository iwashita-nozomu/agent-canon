<!--
@dependency-start
contract policy
responsibility Documents プロジェクト全体の運用規約 for this repository.
upstream design ../contracts/github-first-module-and-devcontainer-policy.md GitHub-first module and devcontainer boundary policy
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
@dependency-end
-->

# プロジェクト全体の運用規約

プロジェクトの設計は [documents](../README.md)、エージェントの運用は [agents](../../agents/TASK_WORKFLOWS.md)、
変更の経緯は対応する Issue・PR からたどれます。[文書の正本](common/05_docs.md)は現在の仕様と根拠を説明します。

## ツールと環境

共有ツールは `tools/` に置き、Rust またはシェルで実装します。[ホストへの導入](../runtime/bootstrap-runtime.md)は
`bootstrap.sh` と `bootstrap/` が担当します。

利用プロジェクトの依存は、そのプロジェクトの [実行環境](../../CONTAINER_OPERATIONS.md) に含めます。
C++ の対象とビルド先は [CMake の構成](../design/cpp-build-layout.md)、実験の配置は
[実験規約](coding-conventions-experiments.md)に従います。

変更範囲の管理には [Git と Issue](../operations/BRANCH_SCOPE.md) を使います。
