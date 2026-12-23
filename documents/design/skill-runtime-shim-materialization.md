<!--
@dependency-start
contract design
responsibility Defines Git-tracked Codex discovery adapters and their canonical skill references.
upstream design ../rule/README.md document naming and Japanese-content rule
upstream design ./README.md design-canon reader route
upstream design ../../agents/skills/catalog.yaml public skill identity, discovery metadata, and command owner
upstream design ../../agents/skills/skill-dependencies.yaml typed prerequisite, successor, order, routing-candidate, and parallel relations
upstream design ../../agents/canonical/skills.md public skill reader/index boundary
upstream design ./skill-tool-invocation-graph.md skill/tool identity, graph projection, and readback contract
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md fresh evaluator and report contract
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_routes.rs deterministic catalog-backed route consumer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph materializer and semantic golden producer
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs graph projection readback checker
@dependency-end
-->

# Skill Discovery Adapters

[カタログ](../../agents/skills/catalog.yaml)がスキル名、説明、本文と配布先の対応を持ち、
[依存辞書](../../agents/skills/skill-dependencies.yaml)が経路を定めます。
Codex は `.codex/personal/skills/<name>/SKILL.md` からスキルを発見し、
必要な手順を `agents/skills/<name>.md` から読みます。

## Adapter-Only / Canonical-Prose Handling

配布用の入口には名前、説明と正本への参照を置きます。手順と判断理由は
[正本](../../agents/skills/README.md#updating-skills)で一度だけ説明します。
本文の修正は正本だけに行います。登録内容が変わる場合はカタログと
対象の `SKILL.md` を直接編集し、Git で同じ変更として配布します。

導入先では管理対象のリンクと利用者の
ファイルを区別し、既存のローカル変更を保ちます。
