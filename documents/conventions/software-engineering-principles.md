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

## 原則一覧

### SEP-01 Contract first

合意した目的を利用側から観測できる振る舞いで捉え、正しさとメモリ安全性を守ります。
[設計の前提](../../agents/skills/agent-orchestration.md#decision-order)が変われば手段も見直します。

### SEP-03 Separation of concerns and single responsibility

同時に変わる状態とその整合性を守る操作をまとめます。
独立に変わる実装を分け、利用側には必要な操作だけを公開します。[構成の判断](../../agents/skills/code-decomposition.md)を参照してください。

### SEP-06 KISS

同じ保証を満たす設計の中で、利用側を含めて状態や依存が少なく、振る舞いを説明しやすい形を選びます。

#### Workload and scale before mechanism

実際の読み書きの頻度から、値を保持する必要性を判断します。
例えば、最後に一度だけ求める合計は元のデータから計算すれば同期が要りません。

### SEP-08 DRY and abstraction admission

同じ理由で変わる規則は一か所に置きます。独立した目的を持つ処理はそれぞれの契約を保ちます。

#### Reuse feasibility support

既存 API と利用側をたどり、必要な動作との差を既存の仕組みで埋められるか判断します。

### SEP-09 Evidence-bounded complete owning unit

変更の影響を受ける利用側を移行し、[役目を終えた経路](../design/responsibility-cleanup.md#duplicate-implementation-retirement)を削除します。
外部への書き込みでは、途中で失敗しても利用者のデータが保たれる設計にします。

### SEP-11 Testability and validation selection

[テスト](coding-conventions-testing.md)は入力から観測できる動作を扱います。
数理上の保証は[論証](../../agents/skills/computational-optimization.md#mathematical-fidelity)で示します。
形式検証の例に [Frama-C WP](https://www.frama-c.com/fc-plugins/wp.html) と [Dafny](https://dafny.org/v4.5.0/DafnyRef/DafnyRef) があります。
