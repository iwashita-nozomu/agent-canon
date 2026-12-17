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

## この文書の読み方

- この文書は、`.codex/` の project-scoped 設定、subagent 定義、hook、runtime settings、model 設定の入口です。
- `Layout` と `Shared Canon` で設定 file と shared canon への接続を確認し、goal、token profile、collaboration、hook context、agent registry は目的別に読みます。
- Codex runtime の設定確認、hook contract や agent registry の readback 前に読みます。

## Layout

- `config.toml`
  - Codex の project 設定
- `agents/*.toml`
  - Codex 用 subagent 定義
- `hooks.json`
  - Codex lifecycle hook 定義
- active hook の入口は `hooks.json` です。host shell adapter の実装は runtime owner が管理します。

## Shared Canon

- 共通入口は [AGENTS.md](../AGENTS.md)
- workflow と skill の正本は `agents/`
- Codex-specific routing は [agents/canonical/CODEX_WORKFLOW.md](../agents/canonical/CODEX_WORKFLOW.md) と [agents/canonical/CODEX_SUBAGENTS.md](../agents/canonical/CODEX_SUBAGENTS.md)
- `.codex/config.toml` records requested runtime values; readback of the file does not establish which limits are effective in the active session. See [Agent Runtime Limits and Results](#agent-runtime-limits-and-results).
- Role registration does not authorize delegation. Use a child only when the parent-selected task route calls for it and the active runtime supports it; carry scope through the native handoff.
- plan mode や permissions のような mode は session 単位です。official Codex CLI では `/plan`、`/model`、`/permissions` を使います
- agent registration は `.codex/config.toml` の `[agents.<name>]` が所有します。`.codex/agents/*.toml` は個別 role の generated view で、readback には下記の native command を使います
- 最初の作業 update では `workflow=<family>`, `skills=<...>`, `review=<...>` を宣言します
- `/goal <objective>` を使う task でも goal は session runtime state に留め、repository へ mirror file を作りません。durable lifecycle evidence が必要な場合は run bundle の `schedule.md` / `work_log.md` を使います
- token 消費を見直す場合は [agents/skills/tokens.md](../agents/skills/tokens.md) を overlay とし、既存 session / role metric から重複 fan-out、再読、過大 tool output を特定します。task 名や見積もり規模から profile / agent mode を先に固定しません

## Goal And Plan Mode

- stable な goal 機能は Codex runtime の既定を使い、project config で feature flag を再列挙しません。
- TUI の user-facing command surface は `/goal`, `/goal <objective>`, `/goal pause`, `/goal resume`, `/goal clear` です。
- `/goal` は session runtime state です。repository-owned durable state が必要な run は `schedule.md`、`work_log.md`、validation evidence を正本にします。
- `/goal <objective>` は session runtime state を記録します。通常の task と同じ workflow selection と実行経路を使い、必要な計画がある場合に `/plan` を選びます。
- subagent coordination が選択経路で必要な場合は、その owner の handoff と lifecycle 手順に従います。

## User-Level Token Profiles

`codex -p <profile>` reads machine-local user config, not this repository.
AgentCanon therefore does not duplicate profile values or assign profiles from
task labels. The project starts from `.codex/config.toml`; an operator may
change a user profile for a fresh session after observed token, latency, or
tool-output evidence identifies a runtime constraint. Profile changes do not
waive workflow gates and do not authorize dropping decision-relevant context.

## Agent Runtime Limits and Results

`.codex/config.toml` records requested values; the selected runtime owns effective
limits and native completion. Use [Capacity And Lifecycle](../agents/canonical/CODEX_SUBAGENTS.md#capacity-and-lifecycle)
for the runtime-version semantics and report effective limits as unverified
when active-session evidence is unavailable. A monitor status alone does not
prove completion. Writer isolation follows
`agents/task_catalog.yaml#role_topology_defaults.same_role_parallel_instances`.

## Hook Context

- project-local hook は `.codex/hooks.json` で宣言し、project config に stable feature flag を重ねません。
- `hooks.json` のactive eventsは `UserPromptSubmit` と `PostToolUse` です。host shell adapterから共有resident dispatcherへpayloadを渡します。legacy `Stop` と `PreToolUse` はinactiveとして空の結果を返します。
- `HOOK_EVENT_CONTRACTS` がイベント、matcher、failure semantics、telemetry を canonical typed table として所有します。`tools/bin/agent-canon codex-hook --contract` は active/inactive event、matcher、failure、telemetry、retired route table を readback します。
- `UserPromptSubmit` は `tools/runtime/dispatch/agent-canon/src/hook_safety.rs` のsecret matcherで高確信のprivate key / API keyを扱います。Git操作は標準Gitと現在の作業範囲・利用者データの保持に従います。
- `PostToolUse` は managed execution resource producer の成功した exact projection だけを in-process validator で forward します。malformed payload、validator failure、spool failure は fail-open です。
- 各 active event は `HookLogContext` を一度だけ使い、payload は fingerprint、event、bounded かつ redacted decision telemetry だけを local spool へ no-replace で書きます。prompt、command、stdout、stderr は保存せず、spool failure は安全判定を変更しません。
- 旧 log mount、cause、OOP、module、library、helper、style、notebook、review、goal、authority、role、reference、summary、auto-sync child は削除せず、`RETIRED_HOOK_ROUTES` と各 owner の explicit command / skill が移行先を示します。これらは active hook hot path ではありません。
- `bash bootstrap.sh --help` は AgentCanon の共有 tool runtime lifecycle を表示します。親 repository への hook/root projection は行いません。

## Model Settings

- `agents/model_profiles.toml` is the canonical typed authority for every
  parent and child model, reasoning, capability, context, return, checkpoint,
  and continuation field.
- `tools/bin/agent-canon evaluate-codex-agent-roles` materializes and checks
  closed `.codex/agents/*.toml` and `agents/agents_config.json` generated views.
- `agents/model_profiles.toml` が child model、reasoning、capability、context、
  return schema、continuation を所有し、canonical materializer が
  `.codex/agents/*.toml` と `agents/agents_config.json` の role projection を生成します。
  role view を手動の model authority として編集しません。
  静的検査は登録したモデル・推論設定と生成結果の一致を確認します。
  各モデルで選べる推論設定は実行時の Codex が判断し、AgentCanon は固定リストを持ちません。
- generated view の更新後は alignment readback を確認し、load 済み session
  との不一致は手動編集せず restart して canonical projection を再読込します。
- Profile aliases describe configured role selections. `integration_executor`
  owns assigned merge/conflict resolution, `publisher` owns authorized Issue/PR
  publication, and `ship_reviewer` owns final approval; the parent selects and
  reviews the route. To confirm a model and reasoning mode, read
  `agents/model_profiles.toml`, its generated `.codex/agents/<role>.toml` view,
  and the active session's model setting. Do not infer the effective model or
  limits from a role alias.
- mode の扱い
  - plan mode や permissions は session 単位で、per-agent TOML には書きません
  - official Codex CLI では `/plan`、`/model`、`/permissions` を使います
- `.codex/config.toml` の `[agents.<name>]` は role registration を所有し、
  model / reasoning authority は `agents/model_profiles.toml`、role TOML は
  materialized readback view です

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
tools/bin/agent-canon check-agent-runtime-alignment --root .
tools/bin/agent-canon evaluate-codex-agent-roles --root . --check-role-views
tools/bin/agent-canon codex-hook --contract
```
