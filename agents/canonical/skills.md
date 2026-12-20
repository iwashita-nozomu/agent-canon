# Canonical Skill Registry

<!--
@dependency-start
contract agent-runtime
responsibility Points readers to the public skill registry and internal routine registry.
upstream design ../TASK_WORKFLOWS.md workflow contract owners
upstream design ../skills/README.md public skill surface contract
upstream design ../internal-routines/README.md internal routine registry
upstream design ./CLI_ENTRYPOINTS.md logical command execution boundary
@dependency-end
-->

Public skill purpose, routing, and discovery paths are catalog-backed in
[`../skills/README.md`](../skills/README.md) and
[`../skills/catalog.yaml`](../skills/catalog.yaml).

Workflow-routed review, validation, and compatibility routines live in
[`../internal-routines/README.md`](../internal-routines/README.md).

## Skill Paths

| 所有 | 入口 |
| --- | --- |
| AgentCanon 正本・登録表 | `agents/skills/<skill>.md` と `agents/skills/catalog.yaml` |
| リポジトリ配布アダプター | `.codex/personal/skills/<skill>/SKILL.md`：正本変更と同じ差分に含める |
| AgentCanon のホスト入口 | `~/.agents/skills/<skill>/SKILL.md`：明示の `$HOME` control root の場合 |
| isolated Codex | `CODEX_HOME/skills/agent-canon`：`prepare` / `launch` が管理 |
| 所有リポジトリのスキル | 対象 subtree の `.agents/skills/<skill>/SKILL.md` |
| 外部スキル | [外部導入と更新](../skills/README.md#external-skill-installation-and-updates)。プラグインと内蔵スキルはホスト側 |

[Codexの検出規則](https://developers.openai.com/codex/skills/)と [bootstrapの所有範囲](../../README.md#source-and-artifact-boundary) が配置を定めます。対象セッションの `SKILL.md` と実ディレクトリから[正本の必要節](../skills/agent-orchestration.md#owner-first-read-trace)を読み、失敗時は同じ source binding のリンク・生成状態を bootstrap 側で確認します。編集は開発 checkout の正本。Git 更新はリンク先へ反映されます。

同じ指示はコンテキスト内で再利用し、圧縮後に必要になった箇所だけを補います。既存のコマンドは [host entrypoint](CLI_ENTRYPOINTS.md#host-entrypoint) でネイティブ argv と選択済み対象を維持します。命名・改修は [可視性](../skills/README.md#skill-visibility-naming)と [スキル更新](../skills/README.md#updating-skills)。

## Official System Skill Delegation

ホスト提供スキルは公開登録表に複製しません。作成は `$skill-creator`、その他は[ホストの担当表](../skills/README.md#official-system-skill-delegation)、配布は[スキル更新](../skills/README.md#updating-skills)。
