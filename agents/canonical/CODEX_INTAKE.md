# Codex Intake

<!--
@dependency-start
contract agent-runtime
responsibility Owns task intake, checkout continuity, bounded context reading, and repository boundaries.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../skills/long-form-writing.md specification input classification and meaning preservation
@dependency-end
-->

Use [Codex Workflow](CODEX_WORKFLOW.md) to select the current phase.

## Optional Context

Read the row that can resolve the current decision. For Skills, use the
[owner-first reading rule](../skills/agent-orchestration.md#owner-first-read-trace).

| Missing decision or active operation | Read only the matching owner/slice |
| --- | --- |
| Repository purpose or workflow overview is unknown | [repository README](../../README.md), [agents overview](../README.md), or [workflow index](../workflows/README.md), whichever answers it |
| Task family or Skill route is unresolved | [routing](CODEX_ROUTING.md#contract-required-skill-set), [task families](../TASK_WORKFLOWS.md), selected `$agent-orchestration` / task-family Skill; [Skill index](../skills/README.md) only for discovery |
| Implementation execution is active | selected `$codex-task-workflow` and task-family Skill; [implementation](CODEX_IMPLEMENTATION.md#5-implementation) |
| Checkout/dependency identity changed or is not established | [identity readback](../COMMUNICATION_PROTOCOL.md#checkout-identity-readback), [branch reuse](#branch-reuse-default); unchanged commands do not retrigger it |
| Subagent delegation is selected | [subagents](CODEX_SUBAGENTS.md); role candidates do not activate themselves |
| A file must be placed or moved | [placement](ARTIFACT_PLACEMENT.md); an existing in-scope path needs no placement survey |
| An active review requires its process | [review process](../../documents/conventions/REVIEW_PROCESS.md) |
| Coordination is required by the selected route | [coordination](../../documents/codex/AGENTS_COORDINATION.md) |
| Python is being edited | [Python conventions](../../documents/conventions/coding-conventions-python.md) |
| Note creation/retention or a structured learning finding is active | [notes lifecycle](../../documents/operations/notes-lifecycle.md), selected [learning Skill](../skills/agent-learning.md) |
| Validation obligations are unresolved | [profile/check matrix](../../documents/runtime/runtime-profiles-and-check-matrix.md); no environment-selection preflight |
| A dependency module is being changed | [dependency owner](../../documents/rule/dependency-module-changes.md) |
| A relevant unresolved hazard or prior failure is identified | the matching [guardrail](../../documents/notes/guardrails/README.md) or [engineering avoidance](../../documents/notes/guardrails/engineering_avoidances.md), not the entire collection |
| Product container work is explicitly in scope | the product's own container documentation and execution owner, not an assumed `docker/README.md` in every checkout |

## Agent Canon Freshness

通常のコード・文書変更は、既存の作業経路で着手します。親のテスト・Docker・CI・GPU は親の
既存 entrypoint を使います。AgentCanon source/runtime が変更対象の場合は
[AgentCanonの更新手順](../skills/agent-canon-update.md) を使います。

## Branch Reuse Default

同じ作業を担うbranch・PR・checkoutを継続します。作業場所、branch、目的と変更範囲は
現在の会話・Issueで確認し、`git status`、対象差分、`git worktree list` で実状態を読みます。
既存の差分・未公開commit・利用者ファイルを保持して進めます。

- 新しいbranchや作業場所が必要なら、標準の `git worktree add`、`git clone`、
  `git switch` を依頼された範囲で使います。新規配置の目安は `workspace/<topic>/<repo>`、
  branch名にはIssue番号を含めます。作成済みの配置はそのまま使います。
- 開始時とPR公開前は [baseの取込みと競合解消](../../documents/rule/repository-topic-clone.md#base取込みと競合解消)
  に従います。
- 衝突する書込みは同じcheckout内で順番に行い、既存の作業状態を保持します。
  他者の変更の採否が必要な部分は保留し、合意済みの独立作業を続けます。
- 利用を終えたcheckoutは、保持する内容の保存先と利用終了を確認し、
  `git worktree remove` または対象cloneの削除を使います。
- [標準Gitのcheckout手順](../../documents/rule/repository-topic-clone.md) を必要な操作に
  適用します。Gitがbranch・worktree・merge状態を所有し、会話・Issueが作業範囲を保持します。

## Context Sweep

依頼された対象・成果物・受入条件を全体として捉え、関係する仕様、実装、利用側をたどります。
確認した事実が成果、進め方、検証を変えるかで調査範囲を選びます。過去の作業記録は、今の
判断に関係する箇所を再利用します。担当や経路を分けるのは、必要な作業が変わる場合です。
実際の範囲更新は [共通の範囲規則](../../ROOT_AGENTS.md#always-on-boundary) に従います。

- `documents/`
- repository-qualified GitHub Issue URLs/numbers and private packet locators
- private `agent-canon-log/knowledge/` (metadata and locator only)
- `documents/notes/knowledge/`
- `documents/notes/guardrails/`
- `documents/notes/failures/`
- `documents/notes/themes/`
- `documents/notes/branches/`
- `documents/notes/worktrees/`
- `documents/notes/experiments/`
- `references/`

memory は固定 packet/read の対象にしません。owner/path、failure evidence、recurrence
decision が選択された後、必要な topic だけを `agent-canon k search` / `k read` で private
logへ on-demand に検索します。stable preference は対象 owner への明示変更として扱います。

Search hits and nominated paths are candidates, not edit authority. Confirm the
selected owner and affected callers/consumers; follow only dependency edges that
can change scope or validation.
Before splitting or retiring an implementation, use the shared
[owner and retirement rule](../../ROOT_AGENTS.md#always-on-boundary) to check
existing assets and callers. A bounded edit needs no broad history scan. When
the next action is settled, proceed through its owner; read the relevant owner
before interpreting or repairing tool output.

## Missing File Or Path Triage

依頼の成果に必要なファイルが見つからないときは、参照元から現在の正本や利用経路をたどります。
テンプレートや AgentCanon が所有するファイルは、該当する正本・配布元で移動や削除の経緯を確認します。
成果に必要な役割を既存の経路で満たせるかを判断し、必要なら担当箇所を修正します。

## Repository Task Boundary

普通の相談、壁打ち、routing-only advice、説明だけの turn は conversational
turn として扱います。その場合は会話だけで応答します。

GitHub Actions run、PR check、GitHub Issue を読むだけの GitHub-only read
inspection は GitHub inspection として扱います。

A local read-only inspection keeps its read-only scope. When work expands to
an authorized file edit, mutation, or a separately requested execution, apply
the selected workflow. Tell the user when the scope, decision, or meaningful
progress changes; do not add a transition message for a routine read.

LCPの全文規則は [`agent-orchestration.md#Local Capability Priority`](../skills/agent-orchestration.md#local-capability-priority) が所有します。このworkflowは、LCPが選択された場合に、そのownerが選んだ既存canonical recordのlocatorだけを参照します。

## ユーザー向け言語

ユーザー向けの作業更新、最終報告、レビュー要約、handoff guidance、
reader-facing docs は日本語で書きます。機械可読の key、command、path、
role id、schema は正本表記を保ちます。

handoff では、この言語方針を必要な文脈とともに伝えます。

## 1. Intake

- ユーザー要求から変更対象と acceptance criteria を短く固定する
- 外部仕様を入力に使う場合は、現行の正本と参照位置を確認し、規範的要求・推奨・例・未決値を
  区別する。仕様入力の扱いは [$long-form-writing](../skills/long-form-writing.md#specification-input) に従う。
  未決値を既定値で補わず、元資料にIDがある要求だけそのIDを再利用する
- Spec Kitを選択した場合は、生成された仕様・設計・タスクを既存request/designの参照として扱い、
  内容の第二正本を作らない。公式資料が示す active feature は `.specify/feature.json` または
  `SPECIFY_FEATURE_DIRECTORY` で決まり、Git branch checkout だけでは切り替わらない。
  environment overrideはfeature.jsonより優先し、core scriptsは指定先をpointerへ書き戻す場合がある。
  `SPECIFY_FEATURE_NO_PERSIST=1` はpointer更新を止めるが、書込み先は変えない。切替時は古いoverrideを
  外し、実際のfeature pathを読み返してから書込みcommandを呼ぶ。
  clarifyの回答は仕様へ戻し、analyzeは読み取り専用として扱い、convergeが追記したtaskは
  実装・受入証拠が得られるまで未完了にする（[quickstart](https://github.github.io/spec-kit/quickstart.html),
  [Agentic SDD](https://github.github.io/spec-kit/reference/agentic-sdd.html),
  [feature environment variables](https://github.com/github/spec-kit/blob/76b80b5f439b7413978c2b28c752a09f92918b3e/docs/env-vars.md)）
- その範囲で必要な context sweep と library sweep を行い、owner・変更面から
  route と検証を選ぶ。調査結果による具体化を、要求範囲の無断拡張と混同しない
- 単独作業では責務・対象・検証を会話で示し、依頼、既存の好み、先例、外部制約、未確定事項を区別する。
  調整・設計・再開で追跡が必要な場合だけ、[引継ぎの正本](../COMMUNICATION_PROTOCOL.md#pre-edit-repository-investigation)
  に従って既存記録に clause ID と出典を残す。
- 質問・deferred / escalation の前に [Decision Order](../skills/agent-orchestration.md#decision-order) で Goal 全体の有効な合意・進捗・残件を確認し、取得できる根拠から不明点を解決する
- 本人の判断・入力・必要な権限が残る場合は、確認済みの根拠と依存する clause を既存記録に明示し、その clause を未完了として保持する。独立した認可済み作業は継続する
- durable user preference は今回 request や repo evidence と結び付いたときだけ task requirement へ昇格する
- 着手時の作業 update で `workflow=<family>`, `skills=<...>`, `review=<...>` を宣言する
- skill を user-facing に書くときは `$skill-name` を既定にし、`skills=<...>` でも同じ表記を維持する
- agent-side の再発防止知識を残す必要がある場合は、選択済み context で
  `agent-canon k search --query <failure-evidence>` を先に実行し、既存 topic は同じ private
  topicへ追記します。独立 topicだけを `agent-canon k/f add` で記録します。raw chatはprivate
  logへそのまま追記しません。
