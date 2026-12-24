# Skill 実装ガイド
<!--
@dependency-start
contract reference
responsibility Documents Skill 実装ガイド for this repository.
upstream design README.md durable document index
@dependency-end
-->


この文書は、repo で使う project skill の実装指針です。
AgentCanon の正本は `agents/skills/` と catalog、project 固有 skill の正本はその repository の `.agents/skills/` です。

## 正本

- skill registry: [agents/canonical/skills.md](../../agents/canonical/skills.md)
- human skill canon: [agents/skills/README.md](../../agents/skills/README.md)
- machine-readable skill catalog: `agents/skills/catalog.yaml`
- artifact placement canon: [agents/canonical/ARTIFACT_PLACEMENT.md](../../agents/canonical/ARTIFACT_PLACEMENT.md)
- CLI entrypoint canon: [agents/canonical/CLI_ENTRYPOINTS.md](../../agents/canonical/CLI_ENTRYPOINTS.md)
- Codex workflow canon: [agents/canonical/CODEX_WORKFLOW.md](../../agents/canonical/CODEX_WORKFLOW.md)
- 生成先と Codex discovery の配置: [Skill Paths](../../agents/canonical/skills.md#skill-paths)

## 方針

公開スキルは [Skill source maintenance](../../agents/skills/README.md#updating-skills)、
用途別の配置は [Skill Paths](../../agents/canonical/skills.md#skill-paths) に従います。
恒久ルールを skill にコピーせず、判断に必要な正本へリンクします。

## 推奨 skill directory

project 固有 skill は対象 repository / subtree の `.agents/skills/<skill-name>/SKILL.md`。
必要に応じて同じ directory の `scripts/`、`references/`、`assets/` に補助資料を置きます。

## 書き方

frontmatter は `name` と適用条件の分かる `description`。本文には判断手順を置きます。

## 整理ルール

[AgentCanon の保守手順](../../agents/skills/README.md#updating-skills) が catalog と
配布 adapter を管理します。利用時生成や別の同期処理は追加しません。
