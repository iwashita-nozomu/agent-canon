<!--
@dependency-start
contract design
responsibility Documents 設計ドキュメント for this repository.
upstream design ../rule/README.md document rule canon
upstream design dependency-manifest-design.md dependency evidence contract
@dependency-end
-->

# 設計ドキュメント

設計ごとの正本へ直接進みます。配置・命名は [文書規約](../rule/README.md)、
role/model は [Codex role/model](codex-spark-implementation-routing.md) を参照します。

## 現在の正本

- [algorithm-implementation-boundary.md](algorithm-implementation-boundary.md): 数学的アルゴリズムと production 実装の責務境界
- [api-surface-traversal-policy.md](api-surface-traversal-policy.md): API surface の探索範囲とたどり方
- [jax_util/algorithm_module_contract.md](jax_util/algorithm_module_contract.md): JAX algorithm module の契約
- [protocols.md](protocols.md): Protocol 層の責務分割
- [cpp-build-layout.md](cpp-build-layout.md): C++ build の配置と構成
- [runtime-debugging.md](runtime-debugging.md): 標準 system / Python 診断の選択、規定実行境界、既存 C++ 診断への導線
- [agent-canon-bootstrap-tool-runtime.md](agent-canon-bootstrap-tool-runtime.md): standalone bootstrap と共有 tool runtime の設計
- [devcontainer/parent-devcontainer-policy.md](devcontainer/parent-devcontainer-policy.md): 親root と AgentCanon source の devcontainer 境界、wrapper、Compose、親 hook
- [experiment_runner.md](experiment_runner.md): `experiment_runner` の契約と実行モデル
- [experiment-topic-template.md](experiment-topic-template.md): single-source experiment topic scaffold、case/visualization owner、raw/summary result layout
- [python-module-group-contract.md](python-module-group-contract.md): Python の structural duplicate analysis と module-group dependency priority
- [entrypoint-owner-map.md](entrypoint-owner-map.md): repository entrypoint の責務と canonical owner への接続
- [tool-skill-routing-refactor.md](tool-skill-routing-refactor.md): tool と Skill の routing 責務分割
- [skill-tool-invocation-graph.md](skill-tool-invocation-graph.md): skill / capability / phase / tool / edge の identity、参照、coverage、readback
- [skill-runtime-shim-materialization.md](skill-runtime-shim-materialization.md): catalog-defined discovery adapter、所有境界、materialization、移行、readback

- [responsibility-rationale.md](responsibility-rationale.md): 責務配置の判断根拠
- [responsibility-scope-management.md](responsibility-scope-management.md): 責務の scope 管理
- [responsibility-cleanup.md](responsibility-cleanup.md): 責務単位の完結、owner dispatch、置換・廃止、統合、検証

- [runtime-log-repository-lifecycle.md](runtime-log-repository-lifecycle.md): AgentCanon-log #4 と AgentCanon #461 の runtime-log repository owner split
- [request-intent-and-update-relation.md](request-intent-and-update-relation.md): 質問回答、明示 write clause、sparse update、既存 cleanup route の compact flow
- [source-owned-dependency-validation.md](source-owned-dependency-validation.md): tracked source を dependency correctness の正本とし、PR receipt を `source` / `skipped` の二値で writer/parser/consumer 間に渡す境界
- [dependency-manifest-design.md](dependency-manifest-design.md): manifest DSL、relation semantics、source-derived projection、および明示 graph analysis の reader route
- [dependency-reference-relation.md](dependency-reference-relation.md): `reference` relation の repository-contained evidence semantics と、parent / authority 経路からの分離
- [parent-repository-audit.md](parent-repository-audit.md): AgentCanon を利用する親 repository 全体の責務別 audit unit、旧 checklist の移行、指摘の修正・完了
- [semantic-responsibility-contract.md](semantic-responsibility-contract.md): semantic delta、obligation、一次検証 owner、hard-edge closure、run-local instance の契約
- [agent-team-module-boundaries.md](agent-team-module-boundaries.md): 独自 task 管理の廃止後に残る role・数理入力・tool-call の責務境界
- [rust-agent-tool-migration.md](rust-agent-tool-migration.md): Agent tool の Rust 移行設計
- [../contracts/remote-execution-repo-contract.md](../contracts/remote-execution-repo-contract.md): remote execution を受ける repo の最小契約

## 追加の module 設計を置くとき

詳細設計が必要なときだけ `documents/design/<topic>/` を追加し、責務・公開境界・根拠を記載します。
実装 path、依存宣言、または親文書の governing source から到達できるようにします。

## 更新ルール

共有 Protocol・runner・topic scaffold の変更では上記の担当設計と連動する registry/retention を更新します。
設計の移動・削除は [参照と到達性](../rule/directory-structure.md#参照と到達性) に従い、索引と利用側を同期します。

## 正本維持ルール

索引は現存する正本だけを参照します。
