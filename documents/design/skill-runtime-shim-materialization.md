<!--
@dependency-start
contract design
responsibility Defines the single schema and materializer for the catalog-defined public Codex runtime skill shims.
upstream design ../rule/README.md document naming and Japanese-content rule
upstream design ./README.md design-canon reader route
upstream design ../../agents/skills/catalog.yaml public skill identity, discovery metadata, and command owner
upstream design ../../agents/skills/skill-dependencies.yaml typed prerequisite, successor, order, routing-candidate, and parallel relations
upstream design ../../agents/canonical/skills.md public skill reader/index boundary
upstream design ./skill-tool-invocation-graph.md skill/tool identity, graph projection, and readback contract
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md fresh evaluator and report contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs deterministic catalog-backed route consumer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph materializer and semantic golden producer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs native v3 readback renderer and byte comparison
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph projection readback checker
@dependency-end
-->

# Skill Runtime Shim Materialization

[カタログ](../../agents/skills/catalog.yaml)がスキル名、説明、本文と配布先の対応を持ち、
[依存辞書](../../agents/skills/skill-dependencies.yaml)が経路を定めます。
Codex は `.codex/personal/skills/<name>/SKILL.md` からスキルを発見し、
必要な手順を `agents/skills/<name>.md` から読みます。

## Adapter-Only / Canonical-Prose Handling

入口は名前・説明・正本リンクだけ。手順は
[正本](../../agents/skills/README.md#updating-skills) に置き、本文変更は Markdown 整形、
登録変更は `skill-shim-materializer materialize` で確認します。
生成先は許可パスのみとし、管理対象リンクと利用者ファイルを区別してローカル変更を保持します。
