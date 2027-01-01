# Skill 実装ガイド

<!--
@dependency-start
contract reference
responsibility Routes skill authors to the canonical registry and keeps the project-skill convention.
upstream design README.md durable document index
@dependency-end
-->

AgentCanon skill は `agents/skills/` とその catalog が所有します。Project 固有 skill は
各 project の `.agents/skills/<skill-name>/SKILL.md` に置きます。

## 正本

[Skill maintenance](../../agents/skills/README.md#updating-skills) owns AgentCanon authoring and
catalog updates. [Skill Paths](../../agents/canonical/skills.md#skill-paths) owns discovery and
distribution.

## 方針

再利用する判断は正本に置いて link します。恒久ルールを skill ごとに複製しません。

## 推奨 skill directory

Project 固有の helper file は skill と同じ directory の `scripts/`、`references/`、`assets/` に置けます。

## 書き方

Frontmatter には `name` と適用条件が分かる `description` を置きます。Task 固有の判断と手順は本文に記載します。

## 整理ルール

Catalog と配布の変更も上記の正本に従います。Project skill に独自の runtime sync route を追加しません。
