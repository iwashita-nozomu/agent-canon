<!--
@dependency-start
contract policy
responsibility Defines general software engineering principles and decision precedence.
upstream design ./README.md convention index
upstream design ../../PHILOSOPHY.md repository philosophy
upstream design ../design/semantic-responsibility-contract.md semantic responsibility and verification
upstream design ../design/responsibility-rationale.md mechanism rationale
upstream design ../operations/notes-lifecycle.md reusable failure notes
downstream design ../design/responsibility-cleanup.md replacement and retirement
downstream design ../../agents/skills/refactor-loop.md behavior-preserving refactor consumer
downstream design ../../agents/skills/change-review.md findings-first review consumer
downstream design ../../documents/notes/knowledge/coding_decision_methods.md external method note
downstream design ./object-oriented-design.md OOP and SOLID specialization
@dependency-end
-->

# ソフトウェア工学原則

## Purpose

設計、実装、リファクタリング、review、validation に適用します。変更に関係する条項だけを使います。

## Reader Map

[判断の優先順位](#判断の優先順位)を見て、[条項表](#clause-map)から必要な項目を選びます。

## 所有境界

一般原則はこの文書、全体方針は [PHILOSOPHY.md](../../PHILOSOPHY.md)、検証責務は [Semantic Responsibility Contract](../design/semantic-responsibility-contract.md)、OOP は [OOP 方針](object-oriented-design.md)、機構の採否は[責務の設計根拠](../design/responsibility-rationale.md)が所有します。案件の記録はそれぞれの設計、Issue、PR、調査ノートに置きます。

## 判断の優先順位

メモリ安全と正しさを守り、未検証の保証は明示します。判断が競合するときは上位の契約を優先します。

1. 明示的な合意、利用者・分野の契約、安全性、正しさ
2. 不変条件、状態、lifecycle の責務
3. 根本原因、到達可能な失敗、復旧
4. 責務、依存方向、権限
5. 検証可能性、再現性、観測可能性
6. 全体の単純さ、再利用、抽象化コスト
7. スタイル

制約は根拠のある担当箇所に置き、同じ判断基準を各文書へ複製しません。

## 原則一覧

[条項表](#clause-map)を参照します。

## 1. Contract、correctness、invariant

### SEP-01 Contract first

明示要求と実装上の契約を分けます。実装契約は要件を守る根拠と影響する caller を示せば変更できます。入力、前提、保証、失敗の意味を弱めて要求変更を隠しません。合意済みの修正は進めます。

### SEP-02 Invariant and state ownership

状態、識別子、transaction、lifecycle の正本と owner を定めます。生成・更新・破棄と失敗時の復旧を同じ owner に保ちます。

## 2. 責務と依存境界

### SEP-03 Separation of concerns and single responsibility

異なる変更理由や契約は分け、同じ invariant や atomic transition を共有する処理は一緒に保ちます。ファイル数や処理形式だけで分割しません。

### SEP-04 Cohesion, coupling, and information hiding

同じ状態と invariant を一つの責務にまとめ、caller には安定した公開契約を示します。内部保存形式や一時的な識別子を理由なく公開しません。

### SEP-05 Dependency direction and authority

方針を実装詳細へ従属させません。副作用を持つ操作の owner は、権限、前提、読戻し、後片付け、復旧を担います。

## 3. 単純さと抽象化の admission

### SEP-06 KISS

単純さは caller を含む全体の API、状態、依存、失敗時の扱いで判断します。同じ契約を保たない変形を単純化として扱いません。

#### Workload and scale before mechanism

workload と性能・保持要件から仕組みを選びます。コスト見積もりや測定を追加するのは、それが採否を変える場合です。

### SEP-07 YAGNI

必要性は現在の要求、実際の caller、外部境界、到達可能な失敗で判断します。

#### Reachability and remedy necessity

実際の入口から対象の状態と観測結果までを追います。到達不能な場合や既存の拒否・伝播・復旧で足りる場合に、重複処理を追加しません。認可と安全境界の確認は維持します。

### SEP-08 DRY and abstraction admission

同じ理由で変わる規則は一か所に置きます。共通 abstraction は複数 caller または安定した外部境界があり、意味と検証方法が明らかな場合に選びます。[命名規約](../rule/naming.md)を参照します。

#### Reuse feasibility support

既存 API と caller の契約を確認し、直接利用、設定、変換、既存実装の拡張で足りない差だけを補います。主要契約の変更は [Decision Order](../../agents/skills/agent-orchestration.md#decision-order) に従います。

## 4. 変更単位と完全性

### SEP-09 Evidence-bounded complete owning unit

根本原因の owner から、契約上影響する caller、副作用、文書、検証までを変更範囲にします。合意した範囲の必須挙動を stub、no-op、固定値で置き換えません。

### SEP-10 Compatibility and migration closure

公開面や実行経路を変える場合は caller を新しい正本へ移し、不要になった旧実装と補助経路を片付けます。[責務整理](../design/responsibility-cleanup.md#duplicate-implementation-retirement)を参照します。

## 5. Verification、再現性、運用

### SEP-11 Testability and validation selection

要求、前提、不変条件、実装と残る確認をつなぎます。型や静的解析、実行 test、形式証明はそれぞれ異なる保証を確認します。変更に関係する保証を最も適した既存経路で確かめ、全 suite や新しい checker を一律に求めません。
形式証明の例は [Frama-C WP](https://www.frama-c.com/fc-plugins/wp.html) と [Dafny](https://dafny.org/v4.5.0/DafnyRef/DafnyRef) です。

#### SEP-11A Guarantee-first mechanism selection

保証したい性質、権限を持つ owner、一次観測を対応づけます。同じ条件の既存証拠を再利用し、追加の gate や同型検証は具体的なリスクがある場合だけ設けます。

### SEP-12 Determinism, idempotency, and reproducibility

決定性が契約なら同じ入力・版・設定で安定した結果を得ます。再適用で不要な変更を起こさず、外部状態のずれへの扱いを定めます。再現に必要な source、設定、環境、入出力を記録します。

### SEP-13 Failure classification and recovery

実装不具合、入力、環境、外部境界、検証不能、競合を区別します。失敗を警告や成功に変えず、状態と必要な復旧を示します。

### SEP-14 Observability and traceability

判断に必要な source、入力、操作、結果を追える形で記録し、秘密や巨大 payload を含めません。未完の作業では範囲、残件、障害、次の行動を示します。

## Evidence model

判断に関係する要求、前提、根拠、結果を担当記録に置きます。所見は具体的な契約や観測可能な影響と結びつけます。

## Consumer integration

### Design and delivery

設計は契約と責務から実装構造を導き、引継ぎでは該当する根拠を参照します。

### Refactor

維持する挙動と許容する構造変更を定め、[変更単位](#sep-09-evidence-bounded-complete-owning-unit)を閉じます。

### Review

変更に関係する条項と専門 review を選びます。全 PR に共通 checklist や追加 gate を課しません。

## Conflict examples

合意や invariant は既存構造・style に優先します。単純化で意味の違い、失敗対応、移行を落としません。

## Clause map

| 条項 | 参照する判断 |
|----|----|
| [SEP-01](#sep-01-contract-first)・[02](#sep-02-invariant-and-state-ownership) | 要求、契約、状態の owner |
| [SEP-03](#sep-03-separation-of-concerns-and-single-responsibility)～[05](#sep-05-dependency-direction-and-authority) | 責務、公開面、権限 |
| [SEP-06](#sep-06-kiss)～[08](#sep-08-dry-and-abstraction-admission) | workload、単純さ、再利用 |
| [SEP-09](#sep-09-evidence-bounded-complete-owning-unit)・[10](#sep-10-compatibility-and-migration-closure) | 完了範囲と移行 |
| [SEP-11](#sep-11-testability-and-validation-selection)・[11A](#sep-11a-guarantee-first-mechanism-selection) | 検証と証拠の再利用 |
| [SEP-12](#sep-12-determinism-idempotency-and-reproducibility)～[14](#sep-14-observability-and-traceability) | 再現性、失敗、traceability |

## 適用と責務

案件の契約と対象分野の owner を通して適用します。
