<!--
@dependency-start
contract policy
responsibility Defines language- and paradigm-neutral software engineering principles and decision precedence for AgentCanon design, implementation, refactor, review, and validation.
upstream design ./README.md convention index and reader route
upstream design ../../PHILOSOPHY.md top-level responsibility and source-of-truth philosophy
upstream design ../design/semantic-responsibility-contract.md semantic action and verification-owner allocation
upstream design ../design/responsibility-rationale.md mechanism rationale and activation boundary
upstream design ../operations/notes-lifecycle.md failed verification topic recording and reuse
downstream design ../design/responsibility-cleanup.md replacement retirement and necessary consumer migration
downstream design ./object-oriented-design.md OOP and SOLID specialization
downstream design ../../agents/skills/comprehensive-development.md cross-surface design and delivery consumer
downstream design ../../agents/skills/code-cleanup.md existing capability comparison and replacement consumer
downstream design ../../agents/skills/refactor-loop.md behavior-preserving refactor consumer
downstream design ../../agents/skills/change-review.md findings-first review consumer
downstream design ../../agents/skills/codex-task-workflow.md implementation and review-remedy decision consumer
downstream design ../../documents/notes/knowledge/coding_decision_methods.md external method and source note
@dependency-end
-->

# ソフトウェア工学原則

## Purpose

言語・実装形態を問わず、設計、実装、リファクタリング、レビュー、検証に適用する。変更する契約・不変条件・責務・失敗に関係する条項だけを使う。

## Reader Map

[優先順位](#判断の優先順位)を先に確認し、目的に応じて[条項表](#clause-map)から参照する。

## 所有境界

全体の方針は [PHILOSOPHY.md](../../PHILOSOPHY.md)、設計判断の一般原則はここに置く。数理上の作用と検証の責務は [Semantic Responsibility Contract](../design/semantic-responsibility-contract.md)、class・継承・Protocol は [OOP方針](object-oriented-design.md)、仕組みを導入する理由と適用条件は [責務の設計根拠](../design/responsibility-rationale.md) を参照する。案件の到達状態は設計、実施と検証の証拠は Issue・PR、外部知見は調査ノートに置く。同じ契約・状態・判断基準に第二の正本を作らない。

## 判断の優先順位

メモリ安全性は全改修の前提。所有権・寿命・有効なアクセス範囲・共有メモリの同期を守る。FFIやbuffer/viewの受渡しも同じ。影響に応じて既存の型検査・静的解析・テスト・sanitizerを選び、未検証の保証は明示する。

1. 最新の明示的なユーザー合意、利用者・分野の契約、安全性・正しさ
2. 不変条件、状態・ライフサイクルの責務
3. 根本原因、到達可能な失敗、後片付け・復旧
4. 責務・依存方向・権限の境界
5. 検証可能性、再現性、観測可能性
6. 単純さ、変更の局所性、再利用、抽象化コスト
7. スタイル

下位の理由で上位の契約を弱めない。到達状態、有効入力、保証、完了の証拠を先に定める。制約は根拠とともに該当操作に一度だけ記載し、判断は設計・引継ぎ・実装・レビューで共有する。

## 原則一覧

[条項表](#clause-map)を参照する。

## 1. Contract、correctness、invariant

### SEP-01 Contract first

明示要求（目的・入力・結果・安全・性能・失敗）と実装上の契約を分けます。後者は要件を守る根拠、保持する性質、影響する利用側と移行を示せば変更できます。入力の縮小、前提の強化、保証の弱化、失敗の成功化を契約整理と呼びません。合意済み修正は進め、目的・権限・重大な未決事項だけ確認します。[検証](#sep-11-testability-and-validation-selection)と[旧経路の終了](#sep-10-compatibility-and-migration-closure)まで扱います。

### SEP-02 Invariant and state ownership

状態・識別子・トランザクション・ライフサイクルに正本を一つ置く。生成・変更・破棄と失敗時の復旧を担う側を所有者にする。利用側は同じ状態、ガード、manifest、キャッシュの識別子を再定義しない。原子性・整合性を守る依存は分割しない。

## 2. 責務と依存境界

### SEP-03 Separation of concerns and single responsibility

変更理由、不変条件、失敗時の挙動、状態の寿命、副作用・権限、利用契約、検証責務が異なる場合に分ける。ファイル数・クラス数は基準にしない。同じ不変条件や原子的な遷移を守る処理は、数理計算・I/Oなどの形式だけで分割しない。分けた所有者は必要最小限の契約でつなぐ。

### SEP-04 Cohesion, coupling, and information hiding

同じ不変条件と状態を一つの責務に集め、他の責務は安定した公開契約だけを使う。一時パス、保存形式、生成順、内部識別子、秘密情報、不要な環境や巨大データを公開契約にしない。診断に必要な状態・入力分類・ソースの識別子は、安定した診断契約として扱える。

### SEP-05 Dependency direction and authority

方針を実装詳細へ従属させず、必要な役割と契約でつなぐ。差し替え・テスト・外部境界の根拠がない抽象層は増やさない。書込み・サービス・プロセス・ファイル・ネットワーク・共有状態では判断と変更を分け、変更の所有者が権限・前提・競合・読戻し・後片付け・復旧を担う。

## 3. 単純さと抽象化の admission

### SEP-06 KISS

標準・既存API・採用済み依存を優先し、改修では根本原因から削除・置換を先に比べます。比較するのは差分行数ではなく、移行後に維持する公開面・状態・依存・不変条件・検証です。導出できる重複状態や不正状態を減らし、浮動小数点・副作用・順序が関わる同値変形の成立条件を示します。失敗対処・移行・検証は省きません。[RC-09](../design/responsibility-cleanup.md#duplicate-implementation-retirement)参照。

#### Workload and scale before mechanism

入力・呼出数・同時実行・保持期間について実測、要求、将来の仮定を分けます。既存機能の基準案で前処理・反復・コピー・I/Oを含む時間と保持資源を比べ、最悪・平均・償却を区別します。定数や環境差が採否を変えるなら正規の入口で測ります。必要を満たす最小案を選び、不足がある場合だけキャッシュ・並列化・API追加を検討します。前提・支配的コスト・採否は既存設計に一度記録します。

### SEP-07 YAGNI

現在の要求、実在する利用側、到達可能な未対応失敗、複数実装の拡張点、外部境界の隔離など、具体的な必要性のない仕組みを作らない。要求済みの挙動・移行・失敗対応・検証を後回しにする原則ではない。

#### Reachability and remedy necessity

入口→許可された入力・状態→制御・データ→観測の経路を追います。別入口・検査後の変更・並行処理・I/O・外部拒否も含めます。未到達なら根拠を示し、既存の拒否・伝播・後片付け・復旧で足りるなら再実装せず、契約不足は所有者で直して到達条件で確認します。試験・仕様・解析を選び、局所契約は所有者側で検証します。認可・安全・外部境界の検証は省きません。[証拠の記録](#sep-14-observability-and-traceability)参照。

### SEP-08 DRY and abstraction admission

同じ意味・契約・不変条件・失敗処理を複製しません。似た文言・処理・式だけでは統合せず、現に複数の利用側または安定した外部境界があり、責務と検証を明確にできるときに抽象化します。フラグで利用側の意味の差を戻さず、別実装を残すなら単位・停止条件・状態責務などの差を示します。既存責務で満たせない場合だけ新設し、単なる専用ラッパーは追加しません。[命名規約](../rule/naming.md)参照。

#### Reuse feasibility support

設計・引継ぎ前の `reuse_survey` では、解決済みの依存版で公開APIと設定を確認し、引数・戻り値・呼出順に要求を割り当てます。型・意味・単位・順序・寿命・失敗・権限の前提が合う既存保証は再利用します。直接利用、設定、最小変換、既存所有者の拡張を先に試し、仕様・実装・失敗から不足を示せた場合だけ独立実装を選びます。観測例と全入力の保証を分け、接続と変わる契約だけを検証し、採否と証拠を同じ設計節に残します。主要契約の変更は [Decision Order](../../agents/skills/agent-orchestration.md#decision-order) に従います。

## 4. 変更単位と完全性

### SEP-09 Evidence-bounded complete owning unit

根本原因の所有者から、契約上影響する利用側、副作用、失敗、後片付け、文書、テストまでを変更対象とする。開始前に契約、状態・寿命、失敗・復旧、移行、旧実装の終了、検証を含む到達状態を定める。順序分割は既に決まった作業の実施順を示すだけ。必須挙動を仮API、stub、no-op、固定値、将来対応で代替しない。合意した小さな範囲でも、その中は完成させる。

### SEP-10 Compatibility and migration closure

公開面・schema・path・identity・実行経路を変えるなら、最新の正本へ利用側を移し、旧実装・alias・wrapper・selector・生成物と専用補助を同じ完成条件で扱う。[RC-09](../design/responsibility-cleanup.md#duplicate-implementation-retirement) を参照する。

## 5. Verification、再現性、運用

### SEP-11 Testability and validation selection

既存設計で、要求→前提・定義→不変条件の導出→実装箇所→残る実行確認をつなぐ。前提の出典と成立を確認し、循環・矛盾・空の有効領域を排除する。型注釈や未実施の確認は保証ではない。

初期状態、到達する各遷移、終了時の要求を確かめる。loop・再帰の停止性は必要な場合に示し、常駐処理は必要な安全性・進行性を示す。失敗・後片付け・原子性を正常経路の証明で代用しない。実コードの演算や型、丸め、メモリ、I/O、並行処理との差と、利用側への移行を照合する。既存テストの期待値を変えるなら要求から導き直し、現行出力をそのまま正解にしない。

テストは不変条件の境界・反例・回帰・利用側接続を検証する。有限テストは全入力の証明ではない。実機性能・外部サービス・実行環境は観測で確かめ、導出を理由に選んだ実行検証を省かない。既存の経路と保証を使い、全suite・環境再構築・新checkerを一律に要求しない。

レビューでは論証、機械検証済み証明、実行試験、未確認を区別する。形式証明は [proof evidence contract](../tools/formal_proof.md#proof-evidence-contract) に従い、checkerと実コードの対応を確認する。自然言語の論証や時間切れを、証明成功・反例・証明不能へ読み替えない。方法の参考：[Frama-C WP](https://www.frama-c.com/fc-plugins/wp.html)、[Dafny](https://dafny.org/v4.5.0/DafnyRef/DafnyRef)。導入義務はない。

#### SEP-11A Guarantee-first mechanism selection

各所有者は `authority -> mechanism transition -> not-guaranteed boundary -> primary observation -> local receipt` を対応付ける。承認・merge・label・Issue等は単独では権限や保証を生まない。

同じ `(candidate_digest, property_ref, owner_ref, execution_plane, tool_input_locator)` の証拠は再利用し、機構・影響関係・入力・ソースが変わるときだけ当該所有者と既存DAGの影響下流を無効化する。統合・公開の所有者は証拠の存在、互換性、依存の閉包を消費し、元コマンドを重複実行しない。`verified` は観測結果であって承認ではなく、`advisory`・`unproven`・`refuted` は要求やblockerを生まない。追加ゲート、同型検証、最低回数は作らない。

### SEP-12 Determinism, idempotency, and reproducibility

決定性が必要な契約では、同じ入力・版・設定から同じ順序、識別子、bytes、選択を得る。乱数・時刻・環境の解決はseed・clock・snapshot・選択規則の責務を定める。再適用で不要な変更を起こさず、外部のずれや想定外の所有者は拒否または明示的に整合させる。再現に必要なソース・設定・実行・環境・入出力の来歴を保存し、固定ファイル一覧や未生成の任意成果物の説明を一律要求しない。

### SEP-13 Failure classification and recovery

実装不具合、無効入力・前提不足、想定内の数値失敗、環境不足、外部の権限・サービス・課金、検証不能、競合・古い状態を区別する。最初の失敗、所有者、状態、再試行・復旧の手掛かりを返し、契約が許さない限り警告・スキップ・成功に変換しない。部分成功と残ったリソースが分かるようにし、後片付け・rollbackを変更責務に含める。

### SEP-14 Observability and traceability

秘密や巨大payloadを除き、入力・状態・ソース・操作・初回失敗・後片付けを必要な範囲で記録します。失敗は既存記録に接続し、依頼または契約がある場合だけ [Notes Lifecycle](../operations/notes-lifecycle.md#failed-verification-record) に従って別topicを作ります。要求→作業記録→条項→branch・PR・差分→検証→採用ソース・成果物・利用版を追えるようにし、未完ならhead・完了範囲・残り・障害・次の行動を残します。

## Evidence model

判断に関係する要求・前提・代案・根拠・結果を担当記録に置く。レビュー指摘は具体的な責務、競合する不変条件、到達可能な失敗、変更する利用側・検証との関係を示す。アクセスや権限の不足は試行した操作と結果、必要な行動を明記する。

## Consumer integration

### Design and delivery

設計は契約・責務・副作用と復旧・検証から実装構造を導く。引継ぎでは条項と案件固有の証拠を参照し、原則を再掲しない。

### Refactor

保つ挙動と許容する構造の差を先に定め、[変更単位](#sep-09-evidence-bounded-complete-owning-unit)を閉じる。

### Review

変更に必要な条項と専門レビューだけを使う。全PRに原則チェックリスト、SOLID報告、否定所見の証拠を要求しない。

## Conflict examples

最新の合意や不変条件は既存の構造・スタイルに優先する。単純化のために異なる意味を統合したり、失敗対応・移行を落としたりしない。

## Clause map

| 条項 | 参照する判断 |
| --- | --- |
| [SEP-01](#sep-01-contract-first)・[02](#sep-02-invariant-and-state-ownership) | 要求、契約、状態の所有 |
| [SEP-03](#sep-03-separation-of-concerns-and-single-responsibility)～[05](#sep-05-dependency-direction-and-authority) | 責務、公開面、権限 |
| [SEP-06](#sep-06-kiss)～[08](#sep-08-dry-and-abstraction-admission) | 規模、削除と置換、再利用 |
| [SEP-09](#sep-09-evidence-bounded-complete-owning-unit)・[10](#sep-10-compatibility-and-migration-closure) | 完成範囲、互換性、移行 |
| [SEP-11](#sep-11-testability-and-validation-selection)・[11A](#sep-11a-guarantee-first-mechanism-selection) | 検証義務、既存証拠の再利用 |
| [SEP-12](#sep-12-determinism-idempotency-and-reproducibility)～[14](#sep-14-observability-and-traceability) | 再現性、失敗、観測と追跡 |

## 適用と責務

案件の設計と、当該分野・言語・検証の所有者を通して適用する。
