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

この文書は、Codex を primary runtime とする場合の subagent routing と inventory の正本です。
shared workflow は [agents/canonical/CODEX_WORKFLOW.md](CODEX_WORKFLOW.md) に置き、この文書は inventory、mapping、activation に寄せます。
permanent team role ownership、required output、write policy は `agents/agents_config.json` を正本にします。
role profile/instruction authority は `agents/model_profiles.toml` と
`tools/bin/agent-canon evaluate-codex-agent-roles` が所有し、`.codex/agents/*.toml`
は closed generated readback view です。
project-level subagent registration と runtime limits は `.codex/config.toml` の `[agents]` と `[agents.<name>]` を正本にします。
prompt、routing、subagent-config drift の監査は `prompt_config_reviewer` を先に通し、
この file は inventory と activation の入口に保ちます。

## Compact request/update projection

[../../documents/design/request-intent-and-update-relation.md](../../documents/design/request-intent-and-update-relation.md) の handoff flow は既存
agent context の再利用を優先します。並行作業を選ぶ場合は実際の依存、write scope、
衝突を考慮し、起動結果と完了結果を区別して会話または native handoff で伝えます。

Runtime collaboration capability and coordination receipts are owned by
[Native Collaboration](../COMMUNICATION_PROTOCOL.md#native-collaboration).
This document only projects the route: read capability from the direct runtime
collaboration namespace, use `direct_peer` only after an `available` readback,
and use an honest `parent_relay` or `durable_artifact` path for
`unavailable`/`unverified` runtimes. Matcher names and `functions.exec` tool
inventories are not capability evidence. Child handoffs record actual operations
and results; parent relay is never relabeled as peer communication.

既存 context の再利用、別担当への handoff、integration の完了は、それぞれの実際の
owner、scope、result と必要な cleanup を根拠に判断します。

## この文書の読み方

- この文書は委任・引継ぎ・起動を扱います。担当と実行設定は [Runtime Surfaces](#runtime-surfaces) を参照します。
- parent agent、writer、reviewer は現在の判断に関係する節と選択済み role の案内を参照します。
- この文書の `parent Sol` は `.codex/config.toml` の parent role projection を
  指すprofile aliasで、physical model名ではありません。child profile authorityは
  `agents/model_profiles.toml` が所有します。
  `.codex/agents/*.toml` と `agents/agents_config.json` の profile fields は
  canonical materializer が生成する readback view です。
- chunked reading では、現在の作業に関係する policy 節だけを開き、
  profile/instruction authority は `agents/model_profiles.toml`、生成済みの
  runtime readback は `.codex/agents/*.toml` で確認します。

## Principles

Apply [Delegation selection](../skills/agent-orchestration.md#delegation-selection)
before assigning a child. The role and profile inventory below describes selected
delegation; responsibilities can remain with the current agent when the workflow
does not require separation.

- role profile/instruction は `agents/model_profiles.toml` を優先し、
  `.codex/agents/*.toml` は generated readback として扱います
- logical role、selected Skills、profile alias、authority は別々に選びます。Direct child を選ぶ場合は `$direct-luna-communication` の bounded packet を使います。
- permanent team ownership、artifact output、write policy は `agents/agents_config.json` を優先します
- role registration は `.codex/config.toml`、configured model/reasoning は
  `agents/model_profiles.toml` を正本にします。Profile alias はrouting labelです。
  実際のmodelとreasoningはregistryおよび生成済みrole viewで確認し、active
  sessionの設定が別にある場合はそのruntime readbackを使います。
- prompt / config drift の reviewer output は hypothesis です。decision-owning
  reviewer または ship reviewer が current snapshot、reachable path、contract、
  witness/static proof を確認して adjudicate し、distinct unresolved risk の
  ときだけ specialist を追加します
- selected coordination/delegation route では parent agent が依頼全体、
  role選択、handoff、結果の統合を保持します。`integration_executor` が選ばれた
  場合はそのroleが実際のmerge/conflict resolutionとtree readbackを行い、
  `publisher` が選ばれた場合はIssue/PR publicationを行います。parentは選択と
  結果の確認を担い、assigned operationを二重実行しません。bounded single-owner
  route や user-guided debugging の executor は各 workflow owner が定めます
- selected route と必要な owner-critical review を解決します。関連する owner
  guidance は Markdown 相対リンクで示しますが、リンク先すべてを読む義務には
  しません。実際の native tool / child results を現在の context で確認し、
  起動結果と完了結果を区別します。
- selected delegation / coordination route だけが write-capable implementer
  handoff を作ります。起動できない場合は実際の原因を利用者または選択済み owner に
  伝え、child に割り当てた unit を親が代替実装しません。bounded single-owner
  execution はこの subagent route の対象外です。
- 調査、レビュー、文書整備は分ける
- 同時起動は、選択したruntimeの実効制約と実際の依存・write conflictを根拠に選びます。設定ファイルの宣言値だけでは実効値としません。
- 探索、レビュー、仕様確認は必要に応じて並行し、write-heavy implementation では実際の依存と衝突を考慮する
- Runtime collaboration limits are owned by the configured runtime; do not derive a separate workflow capacity budget.
- child の起動だけで作業完了とせず、実際の完了結果を確認します。monitor status
  は補助的な readback であり、それだけで完了を判定しません。
- handoff fields and the fresh-subagent capsule are owned by
  [COMMUNICATION_PROTOCOL](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule).
  Use its selected-task context and role boundary; attach route-specific artifacts
  and gate status only when that route requires them. Reuse an active agent only
  when its owner, context, authority, and validation remain compatible.
- reviewer には対象 path list、checker summary、structured dashboard / drilldown、該当 canon 節を先に渡します。
- theorem-driven、algorithm、implementation handoff では、同 protocol に従って対象の性質と public entrypoint を示します。親は選択した検証で返却結果を確認します。
- `計画レビュー`、`詳細設計レビュー`、`文書通読レビュー`、論文 draft の
  reviewer、学術文章の notation/logic reviewer は、owner-critical な
  validation または unresolved branch が選択した場合だけ起動する。初回reviewは
  実装者から独立させます。修正後は、割り当てられた同じreviewerで addressed
  blockerと無効化された根拠だけを再確認し、広いreviewを繰り返しません。
- 実装では既存コード、既存の命名、既存の文書スタイルの踏襲を優先する
- Codex の role ごとの model / reasoning 設定は `agents/model_profiles.toml` を正本にし、`.codex/agents/*.toml` は registry-generated view とする
- `implementer.codex_agents` は canonical model/profile registry の generated view です。選択済み typed route の implementer role/profile と必要な owning review を使います。選択した reasoning profile は ambiguous design、causal repair、cross-owner integration、review を所有します。
- 分割境界は差し替え可能性で判断します。別実装、別証明、別 validation oracle、別 review decision に置き換えられる単位なら worker scope にできます。数理的に差し替えが起きない境界、記法だけの境界、固定 context、同じ oracle を共有する連続導出は、過剰な subagent 分割を避けて同じ input packet に残します。
- capacity や model の制約に遭遇したら、実際に得られた情報に基づき owner と次の作業を選び直します。
- 設計・scope 判断、曖昧な実装判断、multi-surface conflict resolution は
  registry-selected reasoning child または integration executor の findings と
  decision-owning reviewer の判定に分け、ship decision は ship reviewer が持つ
- plan mode や permissions のような mode は session 単位の設定として parent session 側で切り替える

## Collaboration Boundaries

- Select a logical role and model/profile from the task need and the existing
  role owners. A role candidate is metadata, not an automatic child launch.
- When delegation is selected, use the configured native collaboration route.
  Record actual launch, completion, and failure separately; neither a plan nor
  a monitor row proves completion.
- Runtime capacity is owned by the selected backend. See
  [Capacity And Lifecycle](#capacity-and-lifecycle) for requested/effective
  distinctions; do not derive a second workflow capacity budget or task fan-out
  quota.
- Writer isolation is owned by `agents/task_catalog.yaml` at
  `role_topology_defaults.same_role_parallel_instances`: serialize same-checkout
  writes; parallel writers require selected distinct checkouts with
  nonconflicting paths and no shared Git or generated/formatter effects.
- Nested child delegation is optional and depends on the selected role's
  responsibility and the native runtime. It is not a required task stage.
- Reuse an active role instance only when its owner, responsibility, context,
  and write authority remain compatible; otherwise choose a fresh assignment
  based on the actual task.
- Owner-produced Decision Sufficiency information can be carried when a
  design decision needs it. It is not a general startup, dispatch, or completion
  gate. The packet semantics remain owned by
  [agent-orchestration](../skills/agent-orchestration.md#decision-sufficiency-packet).
## Handoff Context Contract

親は [引継ぎ用の共通項目](../COMMUNICATION_PROTOCOL.md#fresh-subagent-context-capsule)
を使い、目的、責務、読む範囲、権限、期待する結果と検証を渡します。
依存範囲・設計票・ツールの型付き引数や結果は、選択した手順に必要なときだけ添えます。
選んだrouterの失敗は、その結果と可能な暫定経路を伝えます。
実際の編集範囲は所有者と依存を確認して決め、リポジトリ全体のパスを編集認可に使いません。

分担しても親は依頼全体を持ち続けます。各子の担当と未確認範囲を確認し、
広い依頼を狭い担当範囲だけで完了扱いしません。手順別の証拠や許可の扱いは
[編集前の調査](../COMMUNICATION_PROTOCOL.md#pre-edit-repository-investigation)を参照します。

## Validation Failure Response Handoff Contract

Handoff packets that include validation, review repair, or closeout authority
must carry the validation-failure-response contract. After any validation
test/check failure, prohibited actions are simplifying, reverting, deleting
intended behavior/tests, weakening the oracle, or downscoping required
validation just to pass. The packet records `failing_contract`, `observation_level`,
`cause_classification`, `intent_preservation`, and `evidence` before
implementation intent changes.

The canonical token-safe `cause_classification` and `intent_preservation` slug
lists are owned by `documents/runtime/runtime-profiles-and-check-matrix.json` and
projected into [documents/runtime/runtime-profiles-and-check-matrix.md](../../documents/runtime/runtime-profiles-and-check-matrix.md). This section is
only the subagent handoff projection: handoffs must carry those five fields and
must cite the runtime profile taxonomy rather than defining a separate slug
list. Implementation bugs, test-oracle/spec mismatches, fixture or environment
issues, stale generated artifacts, unrelated failures, and approved-design /
user-request conflicts follow the owner routes named by the runtime profile
taxonomy.

For local merge conflicts, use the existing integration owner to review the
actual native Git conflicts against their source owners and read back the
integrated tree. Preserve unrelated or unknown user state; do not add a second
conflict/rework artifact contract to the handoff.

## Coordination

Selected coordination routes use native handoff and current source/results.
Markdown links point to conditional owner guidance, not a mandatory graph or
read-set. Use actual native launch, completion, and failure results to assess the
work; existing Eval or owner review judges missing or unnecessary work, while a
route difference alone is not failure. Keep a compatible active agent when its
owner, scope, and authority still fit; separate independent work only when the
selected route requires distinct responsibility or write boundaries.

## ユーザー向け言語ポリシー

人間向けの更新、レビュー要約、handoff guidance、reader-facing docs は日本語で
書き、機械可読の key、command、path、role id、schema は既存の正本表記を保ちます。
選択された coordination route の言語 readback は既存 lifecycle owner を使います。

## 契約完全実装ポリシー

Implementation completeness follows [Codex Implementation](CODEX_IMPLEMENTATION.md)
and the selected route. This document does not copy its contract fields, gate names,
or completion evidence into a coordinator packet.

## Handoff 前スコープポリシー

Handoff scope follows the current cause, constraints, guarantee, and selected owner.
Use [Codex Intake](CODEX_INTAKE.md) for the bounded context decision and
[Communication Protocol](../COMMUNICATION_PROTOCOL.md) for the capsule. Do not
materialize a route-independent scope-discovery sequence here.

## Quality Check 既定ポリシー

Review activation follows the selected workflow's owning review gate. Candidate
roles and quality artifacts are not materialized by this inventory; use the selected
review owner when a distinct unresolved claim or risk requires it.

## Subagent Return

If a child has not returned a result, do not infer completion from a timeout or
monitor status. Use the runtime's available status and the actual workspace
result to decide whether to wait, continue disjoint work, or revise the handoff.
Do not retry a failed mutation unless its premises have changed; preserve any
active writer's scope until its actual completion or an explicit cancellation.

## Empirical Skill Evaluation Lifecycle

`skill_evaluator` is an optional specialist with activation
`explicit_empirical_skill_evaluation`. Use the catalog's `skill_evaluation`
family and selected role guidance when that route is chosen. Keep the evaluator
read-only and artifact-only; the evaluation reviewer owns scoring and
convergence. The evaluator prompt uses
the current Scenario Packet, packet-listed files, `do_not_read`, and fixed
output schema. The [Prompt and Skill Evaluation
Checklist](../../documents/codex/prompt-skill-evaluation-checklist.md) is the
single owner for report scoring, convergence, and completion criteria.
The evaluator's `mini_skill_evaluator_medium` profile is reserved for this
explicit T14 lane; no permanent team role uses it. The alias does not name the
physical model. Inspect the registry and generated role view for configured
model/reasoning, and use active-session readback when effective settings matter.

1. Parent Iteration 0 freezes two answer-free Scenario Packets: `full` and
   `changed`. Each packet carries the full Prompt Under Test text and path,
   Canonical Target Files, Prompt Dependency Files, requirements/checklist,
   method, and fixed report grammar. Expected commands, expected artifacts,
   answers, prior evaluator reasoning, and prior results stay in parent-local
   evidence.
2. Each iteration launches a fresh `skill_evaluator` instance for exactly one
   scenario. Every scenario, iteration, and malformed-report rerun receives a
   new instance. Fresh provenance includes a unique instance ID,
   iteration ID, and Scenario Packet digest.
3. A malformed report is unscored and rerun with a new fresh evaluator on the
   same frozen packet. It is neither a pass nor a convergence iteration.
4. After every return, the evaluation reviewer scores the observed `Output` and
   requirement observations by the checklist. The evaluator's
   `evaluation_status` reports validity only; it emits no reviewer score or
   convergence status. The evaluation reviewer artifact owns
   `parent_score_percent`, `parent_critical_pass`, and feedback / learning
   resolution.
5. Use the checklist's two frozen packets for each iteration and its stated
   convergence and completion rules. Do not add an implicit third case or infer
   a hold-out result. A claim about unknown-case generalization requires an
   independent fixture and acceptance criteria defined before evaluation.

The evaluation reviewer records packet digest, evaluator provenance, raw report,
parsed requirements, `parent_score_percent`, `parent_critical_pass`, retry count,
ambiguity, and convergence decision as specified by the checklist. The evaluator
receives exactly the packet-listed files. Team context and prior reports stay in
parent-local evidence.

## Skill-Level Responsibility Boundaries

Subagent role は必要な責務に応じて選びます。actual tool results や選択済み workflow
の記録が必要作業の欠落、不要な作業、または role scope 混線を示す場合、owning
skill/reviewer が判断し、parent は結果を既存 handoff route で relay します。

| Evidence Surface | Owning Skill | Subagent Responsibility Split |
| --- | --- | --- |
| log archive API、structured dashboard、routing miss、selection gap、actual execution records | `agent-log-analysis` | log-analysis owner が context artifact を生成し、`prompt_config_reviewer` は prompt / config drift、`docs_workflow_steward` は workflow / skill wording、`project_reviewer` は repo-wide operational risk を別 packet で見る。parent は launch/relay/status だけを担当する |
| repository layout、root shared view、responsibility scope、directory README、import boundary、project `.codex` / `.agents` view と personal `~/.codex` の境界 | `structure-refactor` | `explorer` は responsibility graph と stale surface、`execution_planner` は move / validation order、write-capable agent は disjoint path mapping、document-flow reviewer は reader route を見る |
| native agent launch and handoff | `subagent-bootstrap` | parent は launch と handoff を所有し、selected role の input packet、scope、validation route を保ちます |

Skill を連鎖させる場合は、前 skill が作った context artifact、handoff
packet、または structure contract を次 skill の input にします。境界は
`allowed_paths`、`do_not_read`、`expected_output`、`validation_route`、
`review_gate` を含む artifact path で渡します。

Tool-result route markers:
- raw checker/stat artifacts -> artifact_reviewer
- reader-facing narrative interpretation -> report_reviewer
- OOP mechanical reports -> oop_readability_reviewer
- repo-wide drift and integration risk -> project_reviewer

## Hook And Tool Feedback To Subagent Protocol

実際の結果から手順・role・handoff の欠陥が分かった場合は、その正本を修正します。
必要な根拠と変更点は会話で伝えます。変更不要の結果ごとに判断台帳、behavior event、
protocol status token を作成する要求はありません。

## Pre-Goal Activation

明示された Goal または現在の依頼と、会話にある契約・方針を使います。
Goal の存在だけでは、事前 fan-out、schedule、handoff file、進捗台帳を要求しません。
担当の追加は、その責務や独立した判断が必要な場合に選びます。

## Codex Command Surface

- official Codex CLI では `/model` で model / reasoning、`/plan` で plan mode、`/permissions` で approval preset を切り替えます
- これらは parent session の設定です。custom agent file の
  `sandbox_mode` と `approval_policy` は親の値を上書きせず、ロールの
  read-only責務を実行時に強制しません
  ([custom agent documentation](https://learn.chatgpt.com/docs/agent-configuration/subagents#custom-agents)).
  特定タスクで実効的な制限が必要なら、親sessionまたはサポートされた
  capability設定を使い、選択したspawn経路で読み戻します
- role TOML は責務とpromptを定義します。そこに強制権限を割り当てたとは扱いません
- runtime が `/agent` を提供する場合は inventory 確認に使います
- `/agent` が使えない runtime では `.codex/agents/*.toml` を直接見ます
- 実行・協調・再開には Codex 標準ツールを使い、範囲と結果を Git と会話で引き継ぎます
- `--task-id` の task-default specialist と default review pack は候補として
  読み込み、owner-critical operation、unresolved branch、または selected
  validation route が有効化したものだけを materialize します

## Built-In Or Project-Scoped Roles
- `requirements_organizer`
  - 変更要求、source bucket、scope、acceptance criteria、reuse target を整理する
- `manager_reviewer`
  - 要件 contract、source bucket、accumulated context resolution、unknown handling を独立に確認する
- `execution_planner`
  - stage 順序、担当 subagent、validation 順序、rollback point を固定する
- `plan_reviewer`
  - 実行計画の順序、review 分離、rollback readiness を確認する
- `detailed_designer`
  - reuse-prioritized の detailed design 文書、Design Side-Effect Map、identifier naming plan を起こす
- `detailed_design_reviewer`
  - 選択済みの設計reviewまたは未解決の設計判断がある場合に、設計文書、Design Side-Effect Map、identifier naming planを独立に確認する
- `document_flow_reviewer`
  - 文書を上から順に読み、用語導入、section 順序、reader-facing side effect、reader path が自然かを確認する
- `citation_evidence_reviewer`
  - 論文主張が citation、figure、table、derivation、appendix、result に辿れるかを確認する
- `notation_definition_reviewer`
  - 記号、略語、technical term、unit、index、assumption の definition-before-use と一貫性を確認する
- `mathematical_correctness_reviewer`
  - 選択されたrole bindingに従い、対象の定義、仮定、導出、実装との対応、検証根拠を関連ソースから確認する。数理的なfindingは対象と根拠を示し、別の責務に属するfindingはそのownerへ渡す
- `logic_gap_reviewer`
  - claim-to-evidence のつながり、hidden assumption、result と interpretation の飛躍を確認する
- `long_form_writer`
  - README、workflow、guide、migration、specification の完成稿を、既存の根拠と構成案から作って親に返す。ファイルは編集しない。実行時の権限は親セッションに従い、ファイルへの反映と読み戻しは選択済みの書き込み担当が行う。graph 分析は明示依頼または具体的な診断目的がある場合だけ選択する
- `test_designer`
  - owning mechanismの確立または修復後も、static analysis、checker、targeted validationで閉じない具体的なoracle/specification/regression/failure riskが残る場合だけ選択する。読み取り専用で最小のtest planと独立oracleを返し、テスト編集・実行・commitやtest SHAは要求しない
- `diff_triage_reviewer`
  - 狭い diff の triage review を境界証拠付きで行い、language-specific reviewer または broad `reviewer` へ上げるかを決める
- `ship_reviewer`
  - 選択された出荷条件に対しuser request、承認済み設計/packet、diff、required validationを照合する。routeが要求するcloseout evidenceだけを確認し、最終出荷判断を担う
- `explorer`
  - 読み取り専用で codebase / docs / workflow の調査を行う
- `reviewer`
  - 読み取り専用で diff と risk を findings-led で洗う
- `python_reviewer`
  - Python diff の型、API境界、親 packet が選択した validation evidence を review する。validation scope は [python-review.md#Validation selection](../skills/python-review.md#validation-selection) と [agent-orchestration.md#Write-Capable Handoff Validation Trust Boundary](../skills/agent-orchestration.md#write-capable-handoff-validation-trust-boundary) を参照し、reviewer が追加の full suite を選択しない
- `cpp_reviewer`
  - C / C++ diff を build、header、ownership、native test 前提で洗う
- `oop_readability_reviewer`
  - `tools/bin/agent-canon oop-<language>-readability` の機械 report を読み、判定値を変えずに reader-facing な文書化、false positive 候補、優先度整理を行う
- `worker`
  - assigned code/docs/test sliceを実装し、変更範囲と実行したcheckを返す。branch mergeは行わず、Issue/PR publicationはpublisher、選択済みbranch integrationはintegration_executor、最終判断はship_reviewerが担う
- `integration_executor`
  - assigned candidate branch mergeまたはnative Git conflict resolutionを行い、関連ownerの状態を確認して統合treeをread backする。製品修正、Issue/PR publication、final ship decisionは担当しない
- `publisher`
  - 明示的なIssue/PR publication routeでのみ、Issue/PRの更新と外部readbackを担当する。branch integrationとfinal ship decisionは担当しない
- `terra`
  - multi-owner dependency closure、context reconstruction、adversarial contradiction validation を担当する conditional read-only specialist candidate。owner closure と context capsule を確認し、accepted / rejected / escalated の handback を parent に返す。always-on、実装、coordinator、general worker、PR 操作、manifest の恒久正本化は担当しない。
- `spark_worker`
  - Abstract Design Frameとapproved design packetで切り出せる低リスク実装、docs sync、test sync、mechanical cleanupを実行する。branch mergeは行わず、選択済みintegrationはintegration_executor、publicationはpublisherが担う。
- `docs_workflow_steward`
  - agent 文書、workflow、adapter file の整理を行う
- `prompt_config_reviewer`
  - `.codex/agents/*.toml`、`.codex/config.toml`、workflow prompt、routing skill の prompt/config drift を読み取り専用で監査する
- `project_reviewer`
  - repo-wide な inventory と workflow health を確認する
- `literature_researcher`
  - 論文、survey、比較論文、仕様資料の調査と先行研究整理を行う
- `report_reviewer`
  - experiment report の根拠と reader-facing quality を確認する
- `skill_evaluator`
  - explicit empirical skill evaluation で、parent-provided の一つの answer-free Scenario Packet だけを読み、固定 Output grammar の observed report を artifact-only で返す。実装、checker、nested agent、scenario reuse は行わない
- `reproducibility_reviewer`
  - provenance、seed、command、environment、rerunability を確認する
- `scientific_computing_reviewer`
  - incremental change、testing、automation、prototype discipline を確認する
- `benchmark_reviewer`
  - fairness、case mix、confounder、benchmark anti-pattern を確認する
- `artifact_reviewer`
  - code、script、raw result、environment、artifact package の十分性を確認する
- `fair_data_reviewer`
  - metadata、命名、result path、再利用性を確認する
- `ml_science_reviewer`
  - assumptions、limitations、uncertainty、reader-facing reporting を確認する

棲み分け:
- `document_flow_reviewer` は design / README / workflow などの top-down readability を見る
- `report_reviewer` は experiment report の evidence traceability と overclaim を見る

## Role Selection by Need

次の表は役割を選ぶための候補です。固定された実行順序、task stage、wave、
全候補の起動を要求しません。具体的な owner、task request、Skill link、
実際の依存・write conflict に基づいて必要な role だけを選びます。

| 作業・確認事項 | role candidates |
| --- | --- |
| 要件 / intake | `requirements_organizer`; local precedent は `explorer` |
| external research / literature | `literature_researcher` |
| execution plan が有用な作業 | `execution_planner`, 必要な場合 `plan_reviewer` |
| detailed design と独立した design review | `detailed_designer`, `detailed_design_reviewer` |
| general prose / academic writing | 原稿は `long_form_writer`、ファイルへの反映は選択済みの書き込み担当。選択した writing Skill に従う。 |
| document flow / citation / notation / logic | 対応する reviewer を具体的な reader risk に応じて選択 |
| implementation | `worker` を既定候補とし、選択された role/profile binding に従う |
| implementation後に未解決の test oracle がある | `test_designer` |
| candidate branch merge / conflict resolution | `integration_executor` |
| authorized Issue/PR publication | `publisher` |
| changed-path / claim / science / report review | 該当する `agents_config.json` role owner |
| final release decision | `ship_reviewer` |

Configured role/model data defines the available candidates. It does not itself
launch work or require a particular sequence.
運用ルール:
- role ごとの詳細な実行制約は `.codex/agents/*.toml` を見ます
- この文書では route と inventory だけを決め、各 role の詳細条件は `.codex/agents/*.toml` に集約します
- parent は担当を実際の責務単位で選び、起動した role とその実結果を記録します。固定された実行順や全候補の起動は要求しません。
- subagent を起動するときは、選択された role の既存 prompt contract と [agents/COMMUNICATION_PROTOCOL.md](../COMMUNICATION_PROTOCOL.md) の context boundary を使います。関連 Markdown link は条件付き案内であり、全リンク先を読む義務にはしません
- context が増えたら capsule artifact を更新して再配送します
- 数理修正の handoff では、対象の式・仮定・問う性質と、関連する定義・実装・検証のソースを渡します。
  必要な情報は課題に応じて選び、足りない前提はソースで調べます。結果や主要方針に関わる
  判断が残る場合は [Decision Order](../skills/agent-orchestration.md#decision-order) に従います。
  書き込み対象は実際の責務から決め、別の責務に及ぶ変更はその owner とともに扱います
- workflow family ごとの prompt 正本は `agents/task_catalog.yaml` の `workflow_families[].subagent_prompt` です
- 一般説明 prose は、読者の構造上のリスクがある場合に `document_flow_reviewer`、要求された範囲が複数 section / 文書に及ぶ場合に `docs-completeness-review` を選びます
- 学術文章では、実際の reader risk に応じて `document_flow_reviewer`、`notation_definition_reviewer`、`logic_gap_reviewer` を選び、複数の reviewer は別々の判断が必要な場合だけ使います
- 作成・投稿段階の論文では、material claim の根拠と読者上の主要なリスクを少なくとも一つの独立した review で確認します。reviewer の人数は固定せず、軽微な研究ノートや箇所修正に全体 review を求めません
- research-driven change では `report_reviewer` と perspective reviewers を default にします

## Checkout Identity at Git Boundaries

`checkout_identity` fields and read-once lifecycle are owned by
[COMMUNICATION_PROTOCOL](../COMMUNICATION_PROTOCOL.md#checkout-identity-readback).
Follow that section at its listed Git boundaries; ordinary commands do not
require another read.

## Parallel Write Safety

- `agents/task_catalog.yaml` の `role_topology_defaults.same_role_parallel_instances` がwriter隔離を一度だけ定義します。同じcheckoutのwriteは直列化し、別checkoutのwriterはownerが選択し、path、Git state、generated/formatter effectが競合しない場合だけ並列化します。
- Role responsibilities may be read-only, but child role files do not enforce sandboxing or approval. The parent session owns execution permissions; use a supported capability setting and verify the selected spawn path when enforcement matters.

Git status and readback establish the current branch and preserve unknown state. Shared checkout mutation follows the assigned responsibility and existing Git authority; the current conversation supplies work scope, without a manager packet or writer registry.

## Codex Model Settings

configured model/reasoning は `agents/model_profiles.toml`、logical role と
Codex executable mapping (`codex_agents`) は `agents/agents_config.json`、native
role registration は `.codex/config.toml` が所有します。
`agents/execution_topology.json` は profile-level dispatch policy を定義します。
`.codex/agents/*.toml` と `agents/agents_config.json` の role views は
`tools/bin/agent-canon evaluate-codex-agent-roles --check-role-views` で読み戻します。
設定を読み込み済みのsessionはrestartし、active model/readbackで反映を確認します。

- `terra` は提示済みの案と根拠を独立検証し、未依頼の新規案の作成や採用判断はしません。
- `document_flow_reviewer` は読者向けの構造・用語・公開APIに変更がある場合に選び、限定的なコード変更だけなら省きます。

## Research Perspective Review Pack

- default triage は `reproducibility_reviewer` に provenance、seed、command、environment、rerunability を見させ、`artifact_reviewer` に code、script、raw result、environment、artifact package の十分性を見させる
- benchmark protocol がある場合だけ `benchmark_reviewer` を追加します
- dataset / result path / metadata が中心の場合だけ `fair_data_reviewer` を追加します
- ML claim / uncertainty / limitation が中心の場合だけ `ml_science_reviewer` を追加します
- workflow / prototype discipline が論点の場合だけ `scientific_computing_reviewer` を追加します
- full pack は `research_perspective_review` を明示したとき、または triage が methodology / benchmark / FAIR-data / ML-science / scientific-computing risk を返したときだけ起動します
- decision-owning reviewer が findings を `fix now`、`follow-up`、`delete-ok`、`rejected` に adjudicate して handoff を返す。`rejected` finding は修復や rollback を起こしません

## Runtime Surfaces

- human routing and inventory canon: `agents/`
- permanent team ownership and write policy: `agents/agents_config.json`
- skill shim: `.codex/personal/skills/`
- Codex project config: `.codex/config.toml`
- generated Codex subagent readback views: `.codex/agents/*.toml`

設定運用メモ:
- role ownership や required output を変えるときは `agents/agents_config.json` を更新します
- project subagent registration と runtime limits を変えるときは
  `.codex/config.toml`、role model / reasoning を変えるときは
  `agents/model_profiles.toml` を更新して canonical materializer を実行します
- role-specific profile/instruction 条件は `agents/model_profiles.toml` の owner
  route で変更し、canonical materializer による generated view regeneration を
  必須とします
- wrapper や root entrypoint は `.codex/agents/*.toml` の参照入口に保ちます
- generation 後は alignment readback を確認し、load 済み session の projection
  freshness は registry materialization と fresh-session restart/readback で回復します

## Role validation

Role inventory and selected review-pack changes use the existing alignment checker:

```bash
tools/bin/agent-canon check-agent-runtime-alignment
```

This validates role references and model/profile projections independently of task progress files.

## Capacity And Lifecycle

Use the selected runtime's actual capacity information only when it changes the
chosen work. For Codex CLI v0.175.0, `max_threads` is an alias for
`max_concurrent_threads_per_session`, `max_depth` applies to V1 and is ignored
by V2, and `job_max_runtime_seconds` is a compatibility no-op
([configuration source](https://github.com/openai/codex/blob/rust-v0.175.0/codex-rs/config/src/config_toml.rs#L3426-L3449)).
The project config records requested values; none of these declarations proves
an effective limit or time bound in the active session. Report effective
capacity as unverified when runtime evidence is unavailable. For child work,
use actual launch, completion or failure, and native handoff results; monitor
status alone does not establish completion. No separate spawn budget,
reservation, or descendant-closeout receipt is required.
