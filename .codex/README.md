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

旧配布の `bootstrap.sh ... codex hook` は廃止済みの実行経路です。
入力が `unsupported_operation` で遮断される場合は、Codex CLI の `/hooks` で
該当する旧AgentCanon定義の配布元を確認してください。AgentCanonの更新では既知の
旧定義をネイティブコマンドに更新します。別のHook、Codexの権限、サンドボックスは変更しません。
変更されたHookはCodexの信頼確認に従い、再起動後の定義を確認します。

## Model Settings

モデル・推論・ロール能力の正本は `agents/model_profiles.toml` です。`config.toml` が登録し、`agents/agents_config.json` は起動条件・引き継ぎなどの運用データを保持します。
`tools/bin/agent-canon evaluate-codex-agent-roles --generate-role-views` で生成し、手編集せず [Native Readback](#native-readback) で確認します。設定と実行中セッションが異なる場合は再起動します。
利用可否は実行中のCodexが判断し、別名は実モデルや制限を保証しません。モード・モデル・権限の切り替えは `/plan`、`/model`、`/permissions` です。

## Astra Persistent を明示して使う

長時間の読み取り専用レビューは、新規Codexセッションで `astra_persistent` を指名します。モデルと推論設定は `agents/model_profiles.toml` と生成済み定義を確認します。
実行環境が未対応なら利用できないと報告し、自動代替や親・他ロールの割当変更はしません。

## Native Readback

`.codex/config.toml` owns the project agent registry, and `hooks.json` owns the
active hook declarations. Read back only the changed surface:

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
tools/bin/agent-canon codex-hook --contract
```
