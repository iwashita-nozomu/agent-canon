<!--
@dependency-start
contract design
responsibility Defines OOP and SOLID guidance for material object-contract changes.
upstream design ./README.md convention index
upstream design ./software-engineering-principles.md general engineering principles and precedence
upstream design ./software-engineering-principles.md shared implementation decisions
upstream design ./coding-conventions-python.md Python projection
upstream design ./coding-conventions-cpp.md C++ projection
upstream design ../design/protocols.md Protocol and type-boundary placement
upstream design ../design/semantic-responsibility-contract.md semantic responsibility and verification owner
downstream implementation ../../bootstrap.sh standalone runtime entrypoint
@dependency-end
-->

# オブジェクト指向設計方針

Martin の SOLID 論、Liskov/Wing の behavioral subtyping、Parnas の information-hiding modularity、Python の PEP 544 を設計語彙の参考にします。
この文書は、class、state、継承、composition、`Protocol`、公開 object model の設計判断を扱います。一般原則は[ソフトウェア工学原則](./software-engineering-principles.md)、言語固有の構文と配置は各言語の規約が所有します。

object contract が実質的に変わる場合だけ関係する節を読みます。class や annotation が存在するだけで OOP / SOLID review を追加しません。

## この文書の読み方

実際の caller、state owner、契約から境界を判断します。SOLID は判断を説明する語彙であり、機械的な設計チェックリストではありません。

## 要約

関数、既存の型、既存 class を先に検討します。新しい型や抽象境界は、責務・状態・lifecycle・差し替え契約を読みやすくする場合に使います。構造だけの変更で利用契約を増やしません。

### Semantic responsibility boundary

意味上の責務を変更するときは [Semantic Responsibility Contract](../design/semantic-responsibility-contract.md) に沿って、責務と検証 owner を決めます。invariant、atomic transition、transaction、lifecycle、effect、consistency、substitutability は一つの意味責務に保ちますが、class、module、file の形を一律に定めません。

### C++ target responsibility

C++ target、header、source、test の配置は project CMake owner と[選択された build profile](../design/cpp-build-layout.md) に従います。実験・結果の lifecycle は別の既存 owner が担います。

## SOLID との対応

| Principle | 設計上の問い |
|----|----|
| Single responsibility | 一緒に変わる責務と状態をまとめ、異なる契約を分けているか。 |
| Open/closed | 現在の variant を既存の合成や API で表せるか。将来予測だけで extension point を増やしていないか。 |
| Liskov substitution | subtype が base contract の入力条件、結果、失敗、invariant を保つか。 |
| Interface segregation | caller が使う最小の role contract に依存しているか。 |
| Dependency inversion | policy と実装詳細の境界に、必要なときだけ安定した abstraction を置いているか。 |

## 規約

### 1. Class を作る条件

class は、名前のある値、状態を守る操作、resource lifecycle、または複数実装が共有する振る舞い契約をまとめる場合に有効です。関数の置き場、将来の可能性、test double だけを理由に新設しません。

### 2. 責務境界

一つの object は一つの主責務と、必要な状態・操作を所有します。計算、I/O、永続化、表示、orchestration は異なる契約や変更理由がある場合に分けます。

### 3. Dataclass と値オブジェクト

不変の設定・結果・通知には値型を使えます。mutable object は更新と lifecycle の owner が明確な状態を持たせます。

### 4. Protocol と抽象境界

`Protocol` は caller が必要とする振る舞いを表します。具象 class の属性一覧を写さず、差し替えや外部境界などの根拠がない単一実装は抽象化しません。[Protocol 設計](../design/protocols.md)を参照します。

### 5. Composition と継承

composition を基本とし、部品の所有・borrow・lifecycle・失敗を明確にします。継承は置換可能な契約の特殊化に限ります。

### 6. 境界で検証する

外部入力や変更可能な trust boundary で必要な shape、type、path、resource、config を検証します。検証済み値を使う内部操作に同じ検査を重ねません。

### 7. Public API と公開面

公開 type と member は言語規約に従って、利用者が必要とする意味と失敗を説明します。型や signature で分かる事実を説明文に重ねません。

### 8. 圏論的な読みやすさ

関数の入力・出力と失敗境界を読みやすく保ちます。純粋な変換と副作用を混ぜるか、分けるかは契約と責務で決めます。identity wrapper や pass-through class に独立の意味がなければ追加しません。

## 禁止事項

class を単なる namespace にすること、責務が読めない public 名、契約を説明しない継承、広い共有 mutable state、`None` sentinel に隠れた public runtime routing、互換 alias の併存は避けます。個別の修正は実際の利用側と owning contract に基づきます。

## レビューでの判断

数や形式ではなく、実際の caller から責務、状態、効果、失敗を確認します。private helper の抽出や class 化を機械的に要求しません。

## 例外

CLI と短い運用 script は関数で閉じて構いません。framework adapter や性能上の必要で形を変える場合は、adapter または public contract に限定して理由を示します。
