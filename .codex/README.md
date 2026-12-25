# Codex Project Setup

<!--
@dependency-start
contract agent-runtime
responsibility Documents Codex Project Setup for this repository.
upstream implementation ./config.toml project-scoped Codex settings
upstream design ../agents/task_catalog.yaml workflow selection and role candidates
upstream design ../agents/canonical/CODEX_SUBAGENTS.md subagent routing
@dependency-end
-->

このディレクトリは、Codex を primary runtime として使うための project-scoped 設定置き場です。

## Layout

- `config.toml`: プロジェクト設定とロール登録。
- `agents/*.toml`: Codex が読む生成済みロール定義（generated view）。

共通入口は [AGENTS.md](../AGENTS.md)、手順の選択は
[Codex Workflow](../agents/canonical/CODEX_WORKFLOW.md)、担当の選択・権限・引継ぎは
[Codex Subagents](../agents/canonical/CODEX_SUBAGENTS.md) に従います。

## Goal And Plan Mode

`/goal` はセッションの状態です。リポジトリに写さず、継続する実行の記録は
既存の `schedule.md`、`work_log.md` と検証結果へ残します。
計画・モデル・許可はセッションで切り替え、stable な機能を feature flag で再宣言しません。

## User-Level Token Profiles

`codex -p <profile>` は端末側のユーザー設定を読みます。プロジェクト側でその設定を
複製せず、消費の見直しは [Tokens](../agents/skills/tokens.md) から行います。

## Agent Runtime Limits and Results

[Capacity And Lifecycle](../agents/canonical/CODEX_SUBAGENTS.md#capacity-and-lifecycle) に従い、確認時は設定上の上限と実効値を区別します。

## Hook

AgentCanon独自Hookは配布・登録しません。Codex標準の権限・サンドボックスとRTKは維持します。
旧版から更新後も入力が遮断される場合は、Codexの `/hooks` で旧AgentCanon定義の配布元を確認し、該当する旧定義だけを取り除いて新しいセッションを開始してください。

## Model Settings

モデル・推論・ロール能力の正本は `agents/model_profiles.toml` です。`config.toml` が登録し、`agents/agents_config.json` は起動条件・引き継ぎなどの運用データを保持します。
`tools/bin/agent-canon evaluate-codex-agent-roles --generate-role-views` で生成し、手編集せず [Native Readback](#native-readback) で確認します。設定と実行中セッションが異なる場合は再起動します。
利用可否は実行中のCodexが判断し、別名は実モデルや制限を保証しません。モード・モデル・権限の切り替えは `/plan`、`/model`、`/permissions` です。

## Astra Persistent を明示して使う

長時間の読み取り専用レビューは、新規Codexセッションで `astra_persistent` を指名します。モデルと推論設定は `agents/model_profiles.toml` と生成済み定義を確認します。
実行環境が未対応なら利用できないと報告し、自動代替や親・他ロールの割当変更はしません。

## Native Readback

`.codex/config.toml` owns the project agent registry.

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
```
