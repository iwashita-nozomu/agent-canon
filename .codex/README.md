# Codex Project Setup

<!--
@dependency-start
contract agent-runtime
responsibility Documents Codex Project Setup for this repository.
upstream implementation ./config.toml project-scoped Codex settings
upstream design ../agents/task_catalog.yaml workflow selection and role candidates
upstream design ../agents/canonical/CODEX_SUBAGENTS.md subagent routing
downstream implementation ./hooks.json project-local hook declarations
downstream implementation ../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs owns the in-process active lifecycle contract
downstream implementation ../tools/runtime/dispatch/agent-canon/src/hook_safety.rs owns pure secret and destructive-Git leaves
downstream design ../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs RETIRED_HOOK_ROUTES assigns former child routes to explicit owners
@dependency-end
-->

このディレクトリは、Codex を primary runtime として使うための project-scoped 設定置き場です。

## Layout

- `config.toml`: プロジェクト設定とロール登録。
- `agents/*.toml`: Codex が読む生成済みロール定義（generated view）。
- `hooks.json`: プロジェクトの hook 宣言。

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

## Hook Context

`hooks.json` は有効な `UserPromptSubmit` と受動的な `PostToolUse` を宣言します。実行・GPU割当・実験結果の転送は行いません。
[`HOOK_EVENT_CONTRACTS`](../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs) が
有効・無効イベント、matcher、失敗時の扱いとログ方針の正本です。
廃止経路の引継ぎ先は同ファイルの `RETIRED_HOOK_ROUTES` を確認します。
操作前後の実効定義は [Native Readback](#native-readback) で確認できます。

## Model Settings

親セッションはユーザーのモデルと推論強度の設定を引き継ぎます。サブエージェントのモデルと役割は `agents/model_profiles.toml` で定義し、`.codex/config.toml` で登録します。
`tools/bin/agent-canon evaluate-codex-agent-roles --generate-role-views` で生成し、手編集せず [Native Readback](#native-readback) で確認します。設定と実行中セッションが異なる場合は再起動します。
利用可否は実行中のCodexが判断し、別名は実モデルや制限を保証しません。モード・モデル・権限の切り替えは `/plan`、`/model`、`/permissions` です。

## Astra Persistent を明示して使う

Codex CLI 0.180.0 では、`~/.codex/persistent.config.toml` に次の設定を置くと
`codex -p persistent` で親セッションを起動できます。

```toml
model = "gpt-6.3-astra"
model_reasoning_effort = "persistent"
```

長時間の読み取り専用レビューを委任するときは `astra_persistent` を指名します。

## Native Readback

`.codex/config.toml` owns the project agent registry, and `hooks.json` owns the
active hook declarations. Read back only the changed surface:

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
tools/bin/agent-canon codex-hook --contract
```
