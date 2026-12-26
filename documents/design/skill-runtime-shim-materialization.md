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

[カタログ](../../agents/skills/catalog.yaml)が ID と説明を持ち、
[依存辞書](../../agents/skills/skill-dependencies.yaml)が経路を定めます。
公開名と本文のパス `agents/skills/<id>.md`、配布先 `.codex/personal/skills/<id>/SKILL.md` は
ID から決まります。名前やパスを明記した既存の登録もこの対応に従います。
省略した依存の一覧は空として扱います。

## Adapter-Only / Canonical-Prose Handling

配布用の入口には名前、説明と正本への参照を置きます。手順と判断理由は
[正本](../../agents/skills/README.md#updating-skills)で一度だけ説明します。
本文の修正は Markdown の整形が対象です。登録内容が変わる場合は
`skill-shim-materializer materialize` で該当する入口を生成します。

生成先は許可されたパスに限ります。導入先では管理対象のリンクと利用者の
ファイルを区別し、既存のローカル変更を保ちます。
