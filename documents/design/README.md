<!--
@dependency-start
contract design
responsibility Documents 設計ドキュメント for this repository.
upstream design ../rule/README.md document rule canon
upstream design dependency-manifest-design.md dependency evidence contract
@dependency-end
-->

# 設計ドキュメント

現在の設計正本への入口です。個別の判断・検証は product/数理/実験 owner、filename・配置は [文書規約](../rule/README.md) が所有します。

## 現在の正本

| 責務 | 正本 |
| --- | --- |
| 数理から実装へ | [アルゴリズム境界](algorithm-implementation-boundary.md)、[公開 API 探索](api-surface-traversal-policy.md)、[JAX algorithm 契約](jax_util/algorithm_module_contract.md)、[Protocol](protocols.md) |
| C++、診断、共有環境 | [C++ build](cpp-build-layout.md)、[標準診断](runtime-debugging.md)、[Bootstrap](agent-canon-bootstrap-tool-runtime.md)、[devcontainer](devcontainer/parent-devcontainer-policy.md)、[remote repo 契約](../contracts/remote-execution-repo-contract.md) |
| 実験と Python module | [runner](experiment_runner.md)、[topic template](experiment-topic-template.md)、[Python module groups](python-module-group-contract.md) |
| Codex・Skill の入口 | [role/model](codex-spark-implementation-routing.md)、[entrypoint](entrypoint-owner-map.md)、[tool/Skill routing](tool-skill-routing-refactor.md)、[呼び出し graph](skill-tool-invocation-graph.md)、[配布 adapter](skill-runtime-shim-materialization.md)、[agent 境界](entrypoint-owner-map.md#agent-coordination-boundary) |
| 責務の整理と検証 | [根拠](responsibility-rationale.md)、[配置 scope](responsibility-scope-management.md)、[cleanup](responsibility-cleanup.md)、[意味と一次検証](semantic-responsibility-contract.md)、[依頼の継続](request-intent-and-update-relation.md) |
| 依存と監査 | [source-owned validation](source-owned-dependency-validation.md)、[依存 DSL](dependency-manifest-design.md)、[reference](dependency-manifest-design.md#dependency-kinds)、[親レポ監査](../../agents/skills/parent-repository-audit.md) |
| 保存と実装移行 | [ログ lifecycle](runtime-log-repository-lifecycle.md)、[Rust 移行](rust-agent-tool-migration.md) |

## 追加の module 設計を置くとき

詳細が必要になった時に `documents/design/<topic>/` へ置き、合意した責務、公開境界、判断根拠と、実装/検証の既存 owner への導線を揃えます。

## 更新ルール

変更した正本と直接の registry/retention 等の読者を同時に更新します。追加・移動・削除は [参照と到達性](../rule/directory-structure.md#参照と到達性) に従います。

## 正本維持ルール

現存する設計正本へ直接リンクし、削除済み階層への案内は置きません。
