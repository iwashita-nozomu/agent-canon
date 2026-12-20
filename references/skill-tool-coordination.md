# Skill and Tool Cooperation Sources

<!--
@dependency-start
contract reference
responsibility Records existing and external guidance considered for Skill/tool cooperation.
downstream design ../agents/skills/agent-orchestration.md owns the common cooperation procedure
@dependency-end
-->

## Existing owners

2026-10-25 JST の AgentCanon main `eb0d3c277e4aa3c8ccada0b7bdef728a062523af` を評価。
[Task routing](../agents/skills/task-routing.md)、[workflow](../agents/skills/codex-task-workflow.md)、
[bootstrap](../agents/skills/agent-canon-bootstrap.md)、[findings](../agents/skills/tool-finding-report.md)
を実際の native interface と結果で接続する。旧 [#1233](https://github.com/iwashita-nozomu/agent-canon/issues/1233)
の operation/binding 記法・固定 packet は採用しない。

## MCP Builder design assessment, 2026-10-25

[Anthropic MCP Builder](https://github.com/anthropics/skills/blob/dbd4588f9e1033efb41dad4bef2f7947c8993d44/skills/mcp-builder/SKILL.md)
の Overview、§1.1、§2.3 を参照。実タスクに合う入力・出力・改善可能なエラーを参考にした。
サーバ実装、依存、固定評価、外部コードやスキル本文は採用せず、実機評価もしていない。

## Anthropic comparison, 2026-10-27

The installed `mcp-builder`, `webapp-testing` and `theme-factory` match official
commit `dbd4588f9e1033efb41dad4bef2f7947c8993d44`, including their Apache-2.0
licenses and supporting files. Codex discovery returned all three enabled.
This comparison uses that snapshot and the public authoring guide below.

| Source | Comparison and adopted change |
| --- | --- |
| [Skill Creator](https://github.com/anthropics/skills/blob/dbd4588f9e1033efb41dad4bef2f7947c8993d44/skills/skill-creator/SKILL.md), overview, Writing Style and Improving the skill | Start from the current stage, explain reasons and remove instructions that add no useful work. The Updating Skills introduction repeated its operative cycle; keep procedure derivation in step 2. Reuse the existing empirical evaluation owner when behavior evidence is needed. |
| [MCP Builder](https://github.com/anthropics/skills/blob/dbd4588f9e1033efb41dad4bef2f7947c8993d44/skills/mcp-builder/SKILL.md), phases 1–4 | Pass the outcome, API references, constraints, acceptance and fixed choices to the selected design/implementation phases. Open choices return as proposals. Select phase 4 when tool-effectiveness evaluation is requested. Generic tool coordination retains its owner. |
| [Webapp Testing](https://github.com/anthropics/skills/blob/dbd4588f9e1033efb41dad4bef2f7947c8993d44/skills/webapp-testing/SKILL.md), decision tree and helper usage | Delegate requested interactions with an existing artifact or running URL and expected behavior; consume actual browser evidence. Static file validation and preview/serving authority remain separate. |
| [Theme Factory](https://github.com/anthropics/skills/blob/dbd4588f9e1033efb41dad4bef2f7947c8993d44/skills/theme-factory/SKILL.md), usage and application | Reuse supplied theme choices and artifact constraints; otherwise follow its showcase/confirmation flow before application. Return palette/fonts to existing authoring. Keep theme assets with the provider and narrative/layout acceptance with slides. |

No universal help-first rule, extra wrapper or external catalog copy was added.
MCP Builder phase 4 specifies ten questions for tool-effectiveness evaluation;
that phase is selected for requests that include that evaluation. Generic Skill
improvement gains no fixed evaluation count/viewer. Selected providers retain
their native procedures for the selected scope. Shared reuse and native-interface
rules remain in ROOT_AGENTS and agent-orchestration; the improvement cycle
retains the required derivation.
Source consistency and discovery establish these connections, not improved
model behavior, token savings or live MCP/browser/deck acceptance.

## Using Superpowers

[Using Superpowers](https://github.com/obra/superpowers/blob/2ce8aa15d05bd57213e6f746f953aafb7ded7a8b/skills/using-superpowers/SKILL.md)
の description、The Rule、Skill Priority を 2026-10-25 JST に確認。広い適用と手順先行が
既存の担当選択と衝突するため、導入・複製・hook 追加なし。比較は source 評価のみ。

## Retrieval

上記 immutable revision が確認資料であり、インストール版の pin ではありません。
