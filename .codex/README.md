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
downstream implementation ../tools/runtime/dispatch/agent-canon/src/execution_resource_projection.rs validates exact PostToolUse projection bytes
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

設定ファイル上の上限と実効値は区別します。
[Capacity And Lifecycle](../agents/canonical/CODEX_SUBAGENTS.md#capacity-and-lifecycle)
に従い、必要なときに実際の制約と結果を確認します。

## Hook Context

`hooks.json` は有効な `UserPromptSubmit` と `PostToolUse` を宣言します。
[`HOOK_EVENT_CONTRACTS`](../tools/runtime/dispatch/agent-canon/src/hook_dispatcher.rs) が
有効・無効イベント、matcher、失敗時の扱いとログ方針の正本です。
廃止経路の引継ぎ先は同ファイルの `RETIRED_HOOK_ROUTES` を確認します。
操作前後の実効定義は [Native Readback](#native-readback) で確認できます。

## Model Settings

- `agents/model_profiles.toml` がモデル・推論設定・役割能力・コンテキスト・返却形式・継続条件の正本です。
  `.codex/config.toml` は Codex にロールと読込先を登録し、
  `agents/agents_config.json` は起動条件・引き継ぎ・論理ロールの運用データだけを保持します。
  `tools/bin/agent-canon evaluate-codex-agent-roles --generate-role-views` は
  Codex が読む `.codex/agents/*.toml` だけを生成します。`--check-role-views` で登録と投影を検査します。
  生成済みファイルは手で変更せず、更新後に readback を確認します。読み込み済みの
  セッションと不一致なら restart し、実際のモデル・推論設定を再確認します。
  利用できる組み合わせは実行中の Codex が判断します。
- `.codex/config.toml` の `[agents.<name>]` がロール登録を管理します。
  プロファイル別名は選択用のラベルであり、実際のモデルや制限を保証しません。
- plan mode と permissions はセッション単位です。Codex CLI では
  `/plan`、`/model`、`/permissions` を使います。

## Astra Persistent を明示して使う

長時間の調査・レビューだけを任せたいときは、AgentCanon のロールを読み込んだ新しい
Codex チャットで「`astra_persistent` にこの範囲をレビューさせて。根拠が揃ったら終了」と指定します。
このロールの作業責務は読み取り専用です。構成されたmodelとreasoning modeは
`agents/model_profiles.toml`と生成済みrole viewで確認し、実際のsessionで
利用できない設定を別のmodelへ置き換えません。
親モデル・Terra・通常のサブエージェントの割当は変わりません。未対応の実行環境では別の設定へ
自動で置き換えず、利用できないことを報告します。

## Native Readback

`.codex/config.toml` owns the project agent registry, and `hooks.json` owns the
active hook declarations. Read back only the changed surface:

```bash
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
tools/bin/agent-canon codex-hook --contract
```
