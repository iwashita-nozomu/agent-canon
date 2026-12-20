<!--
@dependency-start
contract design
responsibility Documents オブジェクト指向設計方針 for this repository.
upstream design ./README.md documents index and discovery path
upstream design ./software-engineering-principles.md general engineering principles, precedence, and abstraction admission
upstream design ./coding-conventions-house-style.md shared implementation style contract
upstream design ./coding-conventions-python.md Python convention entrypoint
upstream design ./coding-conventions-cpp.md C++ source/header ownership and target boundary
upstream design ../design/protocols.md Protocol and type-boundary placement contract
upstream design ../design/semantic-responsibility-contract.md semantic responsibility allocation and hard-edge grouping
downstream implementation ../../tools/catalog.yaml records OOP tool catalog status
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates OOP catalog entries
upstream implementation ../../bootstrap.sh standalone runtime entrypoint
@dependency-end
-->

# オブジェクト指向設計方針

この文書は、agent-canon が共有する OOP 的な設計判断の正本です。
[ソフトウェア工学原則](./software-engineering-principles.md) の一般原則と判断順序を、
class、state、inheritance、composition、`Protocol`、public object model に特殊化します。
一般的な contract、責務、KISS / YAGNI / DRY、変更単位、failure、traceability は
この文書へ複製しません。

この文書は、object contract が material に変わる場合だけ追加で読みます。class、dataclass、
annotation、parser model、public type が存在するだけで OOP / SOLID review を起動しません。
特定言語の syntax ではなく、責務、状態、契約、拡張点をどの単位に置くかを固定します。
Python 固有の型注釈、命名、`Protocol` 配置は
[Python コーディング規約](./coding-conventions-python.md) と
[Protocol 設計](../design/protocols.md) を併読します。
C++ の source/header ownership、target interface、build/test/experiment boundary は
[C++ コーディング規約](./coding-conventions-cpp.md)、[C++ build layout](../design/cpp-build-layout.md)、
および `cpp-review` の project-native validation route を併読します。

## この文書の読み方

最初に一般原則の material clause と owning contract を読み、object model が判断を変える場合だけ
この文書を使います。この文書は class を増やすためではなく、責務、状態、契約、拡張点の境界を
決めるための OOP 方針です。まず要約と SOLID との対応で専門判断の語彙を確認し、規約で class
作成条件、責務境界、状態、公開面、継承、composition を読みます。禁止事項、機械評価、Finding
から Decision への triage、例外は、checker finding や設計 review の扱いを決めるときに使います。
SOLID は全変更を採点する checklist ではなく、object contract の具体的 risk を分類する見出しです。

## 要約

- OOP は class を増やす技法ではなく、責務と契約の境界を明示するために使います。
- まず関数、値オブジェクト、既存 `Protocol`、既存 class を再利用し、新しい class は最後に追加します。
- 状態を持たない処理は class にせず、関数または既存の適切な module boundary に保ちます。
- helper の配置は caller contract、state ownership、dependency direction の evidence で決めます。checker は private helper や機械的な関数分割を要求しません。
- 不変の設定、結果、通知は `@dataclass(frozen=True)` などの値オブジェクトで表します。
- 差し替え境界は具象 class ではなく、最小の振る舞い契約で受けます。
- 継承は契約の特殊化に限定し、実装共有のための深い継承階層を禁止します。
- composition を既定にし、所有する部品と lifecycle を明示します。
- `None` を渡して内部で runtime 分岐する設計より、型、値オブジェクト、`Protocol`、`Optional` を外した別 entrypoint、または variant boundary で静的解析へ委譲します。

### Semantic responsibility boundary

意味上の責務を変更するときは、[Semantic Responsibility Contract](../design/semantic-responsibility-contract.md)
で delta の action と obligation の primary verification owner を先に割り当てます。
invariant、atomic transition、transaction、lifecycle、effect、consistency、
substitutability は semantic grouping の hard edge として扱いますが、そこから
class、module、file、directory の形を機械的に要求しません。OOP の構造判断は
責務、状態、契約、dependency direction の evidence に戻します。

### C++ target responsibility

- Production target と reusable interface の名前/ownership は project CMake owner が選びます。
- Test / experiment targets は selected profile 内で production provider を consume する consumer です。
- Aggregate target がある場合、それは project-defined build grouping だけを表し、run/result publication を所有しません。
- Public header、implementation、CTest source、native experiment source の paths は
  [cpp-build-layout.md](../design/cpp-build-layout.md) が定める selected profile に対応づけます。
- Target graph の dependency direction は consumer → provider とし、external effect、run config、
  result retention は既存 lifecycle owner に接続します。

## SOLID との対応

SOLID は、この文書の責務、状態、契約、公開面の規約をレビュー時に並べ替える見出しとして扱います。
一般原則の優先順位、KISS / YAGNI / DRY、abstraction admission は
[software-engineering-principles.md](software-engineering-principles.md) が所有します。この section は object model が material に
変わる場合の specialization であり、全 change へ一律適用しません。

- Single responsibility: 曖昧名、state 過多、副作用混在、不要 wrapper、責務語彙の広がりを同じ責務境界の risk として読む。
- Open/closed: `Optional` / `None` / `nullptr` routing や深い分岐を、現在の variant 契約と既存の拡張点に照らして確認する。signal だけで variant や entrypoint の増設を要求しない。
- Liskov substitution: base class 過多を、置換可能な契約として読める継承かどうかの確認対象にする。
- Interface segregation: public method / field / parameter 過多を、利用側が必要とする最小契約へ分ける候補として読む。
- Dependency inversion: public annotation 欠落や `Optional` 境界を、具象詳細へ寄りすぎた抽象境界の risk として読む。

SOLID signal は設計レビューの入口です。実際の呼び出し元、周辺の契約、例外規約を確認します。

| Principle | Source-informed meaning | Local implementation contract |
| --- | --- | --- |
| Single responsibility | change reason / change actor で責務を切る。 | class / function / module の主語を 1 つの責務語彙に固定し、計算、IO、persistence、rendering、orchestration、reporting を分ける。 |
| Open/closed | 安定した policy を extension point で拡張可能にする。 | 現在の variant と利用者契約を既存 API の直接利用・合成で表す。より単純な既存手段では満たせない不足を根拠に、必要な拡張点を選ぶ。将来予測だけで registry や新 API を追加しない。 |
| Liskov substitution | subtype は supertype の証明済み性質を保存する。 | 継承は置換可能な契約の特殊化に限定し、入力条件、戻り値、例外、invariant、history property を保存する。 |
| Interface segregation | client は使う role contract だけへ依存する。 | fat Protocol / ABC / class surface を caller role ごとの role-specific contract に分ける。 |
| Dependency inversion | high-level policy と low-level detail は stable abstraction に依存する。 | composition root / factory / adapter で具象生成を閉じ、policy layer は `Protocol`、typed value、stable interface を受ける。 |

この表は Martin の SOLID 系 article、Liskov/Wing の behavioral subtyping、
Parnas の information-hiding modularity、Python の PEP 544 Protocol から得た
設計語彙を、AgentCanon の 設計レビューの指針にしたものです。判断は実際の利用側・契約・設計資料に基づきます。

## 規約

### 1. Class を作る条件

新しい class は、次のいずれかを満たす場合だけ追加します。

- 不変データに名前を与え、複数箇所で同じ意味として受け渡す。
- 変更可能な状態と、その状態を守る操作を 1 つの責務として閉じ込める。
- 外部リソース、process、session、connection の lifecycle を明示的に管理する。
- 複数の実装が同じ振る舞い契約を満たす必要がある。
- 既存 class または `Protocol` の特殊化として、domain の意味を明確にできる。

次の目的だけで class を作ってはなりません。

- 関数を名前空間にまとめたいだけ。
- 1 回しか使わない短い処理を「将来拡張できそう」という理由で包む。
- `self` を使わない static method の集合を作る。
- 既存関数や既存 dataclass で足りる処理を別名で再実装する。

### 2. 責務境界

1 つの class は、1 つの主責務だけを持たなければなりません。
入力検証、状態更新、永続化、通知、集計、表示を 1 class に詰め込むことを禁止します。
複数段階が必要な場合は、値オブジェクト、service function、writer、renderer、scheduler などに責務を分けます。

public method は class の責務語彙で命名します。
内部手順名、環境都合、暫定実装名を public method に出してはなりません。

### 3. Dataclass と値オブジェクト

設定値、結果、完了通知、検証済み入力のような値は、言語が提供する軽量な値オブジェクトで表します。
Python では `@dataclass(frozen=True)` を既定にします。

mutable object は、進行中の process state、cache、accumulator、resource handle のように更新責務が明確な場合だけ許可します。
mutable object を使う場合は、どの method が状態を変えるかを docstring または責務コメントで分かるようにします。
object は必要以上の member を抱えてはいけません。
member が増える場合は、値オブジェクト、state owner、adapter、service function へ分割できないかを先に確認します。

### 4. Protocol と抽象境界

呼び出し側が必要とする振る舞いだけを契約にします。
具象 class の全属性を `Protocol` に写してはなりません。
`Protocol` を追加する場合は、[Protocol 設計](../design/protocols.md) の条件を満たす必要があります。

実装側は、具象 class へ直接依存する前に、既存の `Protocol`、`TypeAlias`、typed dataclass で受けられないか確認します。
ただし、具象実装が 1 つしかなく、差し替え境界もない場合に `Protocol` を増やすことは禁止します。

### 5. Composition と継承

既定は composition です。
ある object が別 object を使う場合は、所有、借用、lifecycle、失敗時の責務を明確にします。

継承は次の場合に限定します。

- 契約または型 family の特殊化を表す。
- 親 class の public contract を壊さずに置換できる。
- 既存設計文書で継承関係が正本として固定されている。

実装共有だけを目的にした深い継承、mixin の多用、親 class の内部状態に依存する subclass を禁止します。
共通処理は helper function、composition された component、または focused value object へ切り出します。

### 6. 境界で検証する

constructor、factory、public method は入口で引数を検証します。
shape、dtype、path、resource availability、config の正規化は境界で一度だけ行います。
内部の深い処理で契約違反が偶然失敗する設計は禁止します。

契約違反の例外には、対象の引数名、期待条件、実際の値の分類を含めます。
ただし巨大 object や秘密値を例外 message に含めてはなりません。

### 7. Public API と公開面

public class、public dataclass、public `Protocol` は module docstring と `__all__` で公開面を固定します。
公開する class は docstring で責務、主要属性、主要 method、利用例を説明します。
内部 class は先頭 `_` を付け、外部から import される前提にしてはなりません。

### 8. 圏論的な読みやすさ

実装を厳密な圏論で証明する必要はありません。
ただし、読みやすい OOP 境界は「射」として読める必要があります。

- public function / method は、入力 domain、出力 codomain、失敗境界が型や名前から読める。
- 純粋な変換 `A -> B` と、IO / mutation / process 起動のような副作用境界を 1 つの関数に混ぜない。
- 合成可能な focused 変換を作り、巨大な手続きで複数の射を隠さない。
- `None` による runtime routing を domain の一部として曖昧にせず、別型、別 constructor、別 entrypoint、`Protocol`、variant で表す。
- helper の配置は責務と依存方向の evidence に合わせ、局所化や抽出を機械的に固定しない。
- 数理的に情報を増やさない identity wrapper、pass-through wrapper、stateless callable class、薄い formatting wrapper は不要構造として扱います。
- 表示用 formatting は domain contract を持つ presentation boundary の場合だけ関数化し、単なる `str(x)` / f-string / `to_string(x)` の包み直しは避けます。

## 禁止事項

- class を単なる namespace として使うことを禁止します。
- `Manager`、`Helper`、`Util`、`Thing` のように責務が読めない class 名を public API に使うことを禁止します。
- `helper`、`util`、`misc` のような責務不明名を module-level public function に使うことを禁止します。
- 継承で実装都合を共有し、置換可能性を説明しないことを禁止します。
- `Protocol` を具象 class の属性一覧として複製することを禁止します。
- mutable state を持つ object を、更新責務や lifecycle なしに広く共有することを禁止します。
- 必要以上の member を object に抱え込み、値オブジェクトや state owner へ分けられる責務を残すことを禁止します。
- `None` sentinel を渡して内部 runtime 分岐で意味を変える public boundary を禁止します。型で表現できる場合は型で表現します。
- 旧 class 名と新 class 名を互換 alias で併存させることを禁止します。
- test double のためだけに production `Protocol` を増やすことを禁止します。

## レビューでの判断

- 数や形式ではなく、実際の利用側から責務・状態・副作用の境界を確認します。
- 深い分岐は同じ場所で読みやすくできるなら分割せず、契約を足さないラッパーは削除します。
- DTOや設定などの意図したデータ境界は、副作用の所有者とは区別します。

## 例外

- CLI entrypoint や短い運用 script では、class 化せず関数で閉じてよいです。
- 外部 framework が class-based interface を要求する場合は、その adapter class を許可します。ただし domain logic は adapter へ閉じ込めず、既存の関数、値オブジェクト、service layer に委譲します。
- performance-critical path では、allocation を避けるために tuple や array を使うことを許可します。ただし public 境界では意味のある型名または docstring で契約を説明します。
