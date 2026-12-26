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
旧版の配布フックは更新処理が取り除きます。

## Model Settings

親セッションはユーザーのモデルと推論強度の設定を引き継ぎます。サブエージェントのモデルと役割は `agents/model_profiles.toml` で定義し、`.codex/config.toml` で登録します。
`tools/bin/agent-canon evaluate-codex-agent-roles --generate-role-views` で生成し、手編集せず [Native Readback](#native-readback) で確認します。
利用可否は実行中のCodexが判断し、別名は実モデルや制限を保証しません。モード・モデル・権限の切り替えは `/plan`、`/model`、`/permissions` です。

## Astra Persistent

親セッションの既定値は `~/.codex/config.toml` の `model` と `model_reasoning_effort` で管理します。
GPT-6.3 Astra の Persistent は `model_reasoning_effort = "persistent"` です。
実行中のスレッドは `thread/settings/update` で次のターンから設定を変更できます。
読み取り専用レビューを委任する場合は `astra_persistent` を指名します。

## Native Readback

`.codex/config.toml` owns the project agent registry.

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
```
