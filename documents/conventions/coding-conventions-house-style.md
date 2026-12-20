<!--
@dependency-start
contract policy
responsibility Documents ハウススタイル規約 for this repository.
upstream design ./common/03_comments.md owns decision-comment meaning and lifecycle
downstream design ./object-oriented-design.md expands OOP policy for class and Protocol decisions
@dependency-end
-->

# ハウススタイル規約

この文書は、この template の実装と正本文書に共通する書き方を固定する正本です。
単なる好みではなく、境界の明確化、型追跡、実行安全性、文書の単独可読性を守るためのルールとして扱います。

## この文書の読み方

一般の[工学原則](software-engineering-principles.md)に対し、ここではPython実装と正本文書の書き方を規定する。

## 要約

実装は[規約](#規約)、既存構造の置換は[実装所有と統合](#25-実装所有と統合-guardrail)を参照する。

## 規約

### 適用範囲

対象は `python/` の実装・テスト、Pythonの `scripts/`、および `documents/`・`README.md`・`QUICK_START.md` 等の人間向け正本文書です。

### 1. モジュール入口

- 公開モジュールと `__init__.py` には [Docstring Semantic Contract](./DOCSTRING_GUIDE.md#semantic-contract) に従って、責務と静的に復元できない意味だけを書きます。公開一覧は複製しません。
- 実装ファイル先頭に `from __future__ import annotations` を置き、`__init__.py` は `__all__` で公開APIを明示します。
- `from X import *` は禁止です。package `__init__.py` のみ例外で、直後の `__all__` で公開名を絞ります。

### 2. 名前と責務

- 公開APIには先頭 `_` を付けず、内部補助・内部状態・暫定実装には付けます。公開名に `util`、`helper`、`misc`、`tmp`、`data` は使いません。
- 読者順序は公開契約・公開入口が先です。共有の内部補助関数は公開入口群の後、単一公開入口に従う補助はその直後です。
- [コメント規約](./common/03_comments.md) に従い、名前・型・配置で責務が分からない関数等の直前に `# 責務:` を1行置きます。コードから復元できない判断・不変条件は、その所有者の最も狭い箇所に記録します。
- 一つの関数に判定・変換・保存・通知の複数段を持たせません。

### 2.5 実装所有と統合 GuardRail

- compatibility-preservation drift は、旧入口、旧名、旧 helper、旧 wrapper、旧 config route を残して caller migration を先送りする状態として扱います。
- duplicate implementation は、同じ責務、同じ normalized body、同じ tool behavior、同じ DSL / contract を複数 path に置く状態として扱います。
- 互換 route が必要に見える場合は、canonical owner、caller migration、削除順序、validation route を同じ変更に含めなければなりません。
- 新しい helper、module、wrapper、alternate route を足す前に canonical owner を確認し、既存 owner の拡張で足りる場合はそちらへ統合しなければなりません。
- contract-complete implementation は、request clause、acceptance contract、Implementation Source Packet、validation route が同じ implementation slice で対応している状態です。
- 要求を縮める implementation shortcut を見つけた場合は、局所実装で埋めず `design_issue_blocker` と evidence を記録して design review へ戻します。
- two-stage refactor は、forced migration で正本 surface と旧 route を移動または削除し、usage-surface repair で全利用面を新 surface へ合わせ、return-gate validation で検証をまとめる手順です。
- この GuardRail は `check-convention-compliance` の `implementation_guardrails` check で marker coverage を検証します。

### 3. 型境界

- 外部に見える契約は `TypeAlias`、`Protocol`、型付き dataclass、または明示的な具象型で表現しなければなりません。
- アルゴリズム本体で `dict[str, Any]`、`tuple[Any, ...]`、`Callable[..., Any]` を契約として使うことを禁止します。
- `cast`、`# type: ignore`、`pyright: ignore` は型境界の設計で解決できる限り禁止します。
- `cast` を使う場合は、runtime 検証または shape/dtype 正規化を先に行い、直前コメントで理由を説明しなければなりません。
- 互換 alias を残して旧命名と新命名を併存させることを禁止します。型 family を変える場合は参照側も同時に更新します。

### 3.5 Protocol の整理

- repo-wide に共有する型境界、`TypeAlias`、基底 `Protocol` は最下位の共有レイヤにある `protocols.py` または `typing.py` に集約しなければなりません。
- domain に依存する特殊化は各 domain の `protocols.py` に置き、共有レイヤの汎用契約を継承して表現しなければなりません。
- `protocols.py` には契約だけを置き、重い実装、I/O、環境変数解釈、アルゴリズム本体を混ぜることを禁止します。
- `protocols.py` は実装 module を import してはなりません。依存は標準ライブラリ、型定義、最下位レイヤの契約に限定しなければなりません。
- 同じ概念の契約を複数の module に重複定義することを禁止します。既存契約を拡張できるなら継承し、新設は最後の手段にしなければなりません。
- 命名 family は `OptimizationProblem` / `OptimizationState` / `Constrained*` のように基底名を保存した特殊化で揃えなければなりません。
- 実験実行系のように共有数値基盤から独立した契約群は別 package の `protocols.py` に分離し、共有レイヤへ逆流させることを禁止します。
- `Protocol` を使う判断は [オブジェクト指向設計方針](object-oriented-design.md#4-protocol-と抽象境界) の導入条件に従います。
- public に export する `Protocol`、`TypeAlias`、契約 family は `__all__` に必ず載せ、import 可能性をテストで確認しなければなりません。

### 4. 入力検証と正規化

- [共通の実装境界](../../ROOT_AGENTS.md#always-on-boundary) に従い、未信頼入力は境界の所有者が検査します。関数やconstructorの形式だけでは再検査せず、必要な認可・安全性・外部境界の検査と失敗は保持します。
- 契約違反には引数名と期待条件付きの `ValueError`。shape・dtype・device変換は境界で一度に行い、明示されない丸め、clipping、型のすり替えはしません。
- 環境変数の解釈はhelperに集め、アルゴリズムに `os.getenv` を散らしません。

### 5. JAX を使う場合の分離

- JAX を使う場合、host 側の組合せ列挙、参照実装、JSON 直列化前処理は NumPy/Python に寄せます。
- device 側で trace される数値計算は JAX 配列と `jax.numpy` / `jax.lax` に寄せなければなりません。
- trace 対象の反復に Python の `for`、`while`、`if` を持ち込むことを禁止します。`jax.lax.fori_loop`、`jax.lax.while_loop`、`jax.lax.scan` を使わなければなりません。
- trace 対象で `bool()`、`int()`、`float()` による JAX 配列の暗黙変換を禁止します。
- dtype を安定させる箇所では `jnp.asarray(..., dtype=...)` または `np.asarray(..., dtype=...)` を明示しなければなりません。

### 6. 状態と副作用

- 設定値、結果、完了通知の不変性と意味契約を保つことを必須とし、既存の適切な不変型を再利用します。
  表現の選択は [Dataclass と値オブジェクト](./object-oriented-design.md#3-dataclass-と値オブジェクト) に従い、
  `@dataclass(frozen=True)` という構文を使うためだけの型追加は要求しません。
- mutable な dataclass は、進行中の process state や accumulator のように更新責務が明確な場合だけ許可します。
- library code での生 `print` を禁止します。デバッグは `jax.debug.print`、構造化ログ、または明示的な CLI 出力 helper を使わなければなりません。
- JSONL や report へ出す値は、直列化前に安全な型へ正規化しなければなりません。

### 7. テスト

- 数値アルゴリズムは既知解または独立した参照実装と比較し、関係するshape・dtype・単調性・不変量・例外を確認します。参照用のNumPy/Pythonループは許可しますが、本実装の複写は禁止です。
- refine・prepare・cache・別経路には互換性または改善方向のテストを用意し、乱数のseedは固定します。

### 8. 文書

- 正本は日本語。識別子・コマンド・パス・設定・API・ライブラリ・規格は原語を保ち、本文の専門語は日本語ラベルを先にします。
- タイトル・短い導入・各 `##` の本文を置き、規約は `## 要約` と `## 規約` を必須にします。
- 概要・判断・根拠は単体で読めるようにし、既存手順や責務・制約の参照だけを添えます。リンクやファイル一覧で本文を代用しません。

## 禁止事項

- package `__init__.py` 以外での star import を禁止します。
- 型注釈のない公開関数を禁止します。
- 共通コメント規約が要求する責務コメントまたは判断コメントを欠く状態を禁止します。
- 境界検証を後回しにして深い内部で失敗させることを禁止します。
- 正本文書に backup、proposal、dated report、run 固有メモを混ぜることを禁止します。
- 文書で `原則`、`望ましい`、`できれば`、`必要なら` を必須条件や禁止条件の代わりに使うことを禁止します。
- compatibility-preservation drift を残すために旧入口、旧名、旧 wrapper、旧 config route を併存させることを禁止します。
- duplicate implementation を複数 path に置くことを禁止します。

## 例外

- `Protocol` のメソッド宣言、`@overload` の stub、dunder method、単純な property は、共通コメント規約の判断を隠さない場合に `# 責務:` コメントを省略して構いません。
- serialization 境界、multiprocessing 境界、外部ライブラリ interop では `Any` や `cast` を最小限に許可します。ただし runtime 検証または前段の正規化を先に書かなければなりません。
- CLI entrypoint と運用スクリプトの人間向け表示では `print` を許可します。ただし library module へ漏らしてはなりません。
