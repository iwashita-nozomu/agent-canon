<!--
@dependency-start
contract agent-runtime
responsibility Documents Codex Subagents for this repository.
upstream design ../task_catalog.yaml task routing catalog
upstream design ../agents_config.json permanent team role ownership and artifact policy
upstream design ../skills/agent-orchestration.md canonical validation trust boundary owner
upstream design ../skills/direct-luna-communication.md bounded direct Luna communication and runtime acknowledgement
upstream design ../../documents/codex/prompt-skill-evaluation-checklist.md empirical evaluation packet and report contract
upstream design ../../documents/design/request-intent-and-update-relation.md compact reuse, parallel handoff, and cleanup projection
downstream design CODEX_WORKFLOW.md workflow consumes subagent routing contract
downstream implementation ../../.codex/config.toml Codex runtime config consumes subagent routing
downstream implementation ../../.codex/agents/oop_readability_reviewer.toml OOP readability report reviewer role
@dependency-end
-->

# Codex Subagents

## この文書の読み方

選択済みの委任だけを扱います。[Codex Workflow](CODEX_WORKFLOW.md) で作業の責務を決め、
[Agent Orchestration](../skills/agent-orchestration.md#delegation-selection) で委任の要否を判断します。
登録された候補を全員起動したり、固定の工程を通したりしません。

## Collaboration Boundaries

- 親は依頼全体、担当選択、許可範囲、結果の統合と確認を保持します。子が担当する
  実装・統合・公開を親が二重実行せず、委任が失敗した場合は原因と選択可能な経路を報告します。
- [Native Collaboration](../COMMUNICATION_PROTOCOL.md#native-collaboration) に従い、
  実際の capability、起動結果、完了結果と失敗を区別して読み戻します。確認済みの direct peer がなければ
  parent relay 等を使い、その経路を実際と異なる名前で報告しません。
- タスクに必要な責務と独立した判断から分割します。実際の依存・競合・検証の共有を考慮し、
  所有者・権限・前提が維持されるときは現役の担当を再利用します。
  初回の独立レビューと、修正後の同じ指摘に対する確認を区別します。

## Handoff Context Contract

[共通の引継ぎ項目](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule) を使い、
目的、責務、読む範囲、権限、期待結果と検証を渡します。選択した手順に必要な設計票・
依存・原本だけを添え、参照先全体を作業範囲や編集認可にしません。
要求・文脈が変わったときは関係する担当に差分を渡し、未確認の範囲を完了扱いしません。

## Validation Failure Response Handoff Contract

テストやレビュー失敗に伴う引継ぎでは `failing_contract`、`observation_level`、
`cause_classification`、`intent_preservation`、`evidence` を残します。
分類は [runtime profile](../../documents/runtime/runtime-profiles-and-check-matrix.md) に従い、
通過だけを目的に挙動・オラクル・検証範囲を弱めません。
Git の競合は権限のある統合担当が実際の差分を解決し、統合後の tree を確認します。

## Empirical Skill Evaluation Lifecycle

明示された empirical evaluation のときだけ `skill_evaluator` を選びます。
[Prompt and Skill Evaluation Checklist](../../documents/codex/prompt-skill-evaluation-checklist.md)
が固定パケット、独立評価、再試行、採点と終了の正本です。
評価者は資料一覧にある answer-free packet のみを受け取る読み取り専用の担当で、
採点・収束判断・既往結果は評価レビュー側に残します。

## Role Selection by Need

候補・責務は `agents/task_catalog.yaml` と `agents/agents_config.json`、
選択したロールの実行時指示は `.codex/agents/*.toml` を見ます。
一般の実装には `worker`、統合には `integration_executor`、認可済みの外部公開には
`publisher`、最終出荷判断には `ship_reviewer` を使い分けます。
テスト設計は未解決の独立オラクル、文書レビューは構成や根拠などの具体的な判断が
必要な場合に限ります。論文の主要な主張は独立したレビューで確認します。

判定結果を渡す先は、それを使う責務で選びます。

- raw checker/stat artifacts -> artifact_reviewer
- reader-facing narrative interpretation -> report_reviewer
- OOP mechanical reports -> oop_readability_reviewer
- repo-wide drift and integration risk -> project_reviewer

## Checkout Identity at Git Boundaries

[Checkout Identity Readback](../COMMUNICATION_PROTOCOL.md#checkout-identity-readback)
の境界で確認し、通常のコマンドごとに繰り返しません。

## Parallel Write Safety

`agents/task_catalog.yaml` の `role_topology_defaults.same_role_parallel_instances`
が正本です。同じ checkout の書き込みは直列化し、別の checkout でも Git state・
対象パス・生成物が競合する場合は並列化しません。読み取り専用の役割責務と、ランタイムが
強制する権限は別です。強制が必要なら親の対応する設定を使い、実効値を確認します。

## Research Perspective Review Pack

[Research Perspective Review](../internal-routines/research-perspective-review.md) を使い、
再現性・成果物を起点に、ベンチマーク、データ、ML主張、計算手順の担当は実際の論点で選びます。

## Runtime Surfaces

- 登録・上限の宣言は `.codex/config.toml`、設定と生成の手順は [.codex README](../../.codex/README.md#model-settings) を参照します。
- 責務・書込み境界は role owner、実際の権限は選択ランタイムが決めます。
- Skill discovery の shim は `.codex/personal/skills/` に置きます。
- [Native Readback](../../.codex/README.md#native-readback) で変更面だけを照合します。

## Capacity And Lifecycle

設定の宣言だけでは、現在のセッションで効く並列数・深さ・時間制限は確定しません。
作業の分割に必要な場合だけ実効制約を確認し、不明なら未確認とします。
状態表示の行は完了の証拠ではありません。実際の返却結果を確認し、未返却のときは待つ、
競合しない仕事を進める、担当を見直すのいずれかを選びます。進行中の書込みに重ねません。
