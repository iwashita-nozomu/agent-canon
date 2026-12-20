<!--
@dependency-start
contract design
responsibility Defines identity, generated projection, and readback contracts for the skill/dependency graph.
upstream design ../rule/README.md document naming and Japanese-content rule
upstream design ../../agents/skills/agent-orchestration.md route and Decision Sufficiency owner
upstream design ../../agents/skills/skill-dependencies.yaml prerequisite, successor, order, and parallel relation owner
upstream design ../../agents/canonical/skills.md reader-facing catalog projection
upstream design ../../agents/internal-routines/design-implementation-correspondence.md universal design-to-implementation correspondence
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs capability and phase route materialization
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs native graph construction, writing, and readback
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs canonical route convention gate
@dependency-end
-->

# Skill / Dependency Graph

[カタログ](../../agents/skills/catalog.yaml)がスキルと機能を、
[依存辞書](../../agents/skills/skill-dependencies.yaml)が前提、後続、
実行順、並列可能な関係を定義します。

`agent-canon skill-dependency-map graph` は指定した外部ランタイムに
JSON と Mermaid を出力します。JSON は各ノードと参照元を保持し、
Mermaid は経路と依存方向を図示します。図の生成は関係を調べるときに使います。
