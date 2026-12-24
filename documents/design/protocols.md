<!--
@dependency-start
contract design
responsibility Documents Protocol 設計 for this repository.
downstream design ../conventions/object-oriented-design.md consumes Protocol boundary rules
@dependency-end
-->

# Protocol 設計

この文書は、repo における `Protocol`、`TypeAlias`、契約 family の置き方と依存方向を定める設計正本です。
実装詳細ではなく、どの層にどの契約を置くか、どこまでを共有契約にするかを固定します。

## 規約

| レイヤ | 配置 | 責務 |
| --- | --- | --- |
| 共有契約 | `python/<package>/protocols.py` または `python/<package>/base/protocols.py`（既存の共有 `typing.py` も可） | domain をまたいで意味が変わらない `TypeAlias` / `Protocol`。標準ライブラリと最小の型依存だけ |
| domain 契約 | `python/<package>/<domain>/protocols.py` | domain 最小型・振る舞いと共有型の特殊化。共有契約に依存してよい |
| 実験実行 | `experiment_runner.protocols` | `TaskContext`、`Worker`、`Scheduler`、`Runner`。数値 domain と独立 |
| 実装 | 各実装モジュール | 対応する契約を使う |

- 別実装への差替えなど具体的な利用があり、既存の具象型や特殊化では足りないときだけ `Protocol` を追加します。
- 名前は基底名を保持し、差分を prefix か suffix の一方で表します。旧名の互換 alias は併存させません。
- 契約は下位の契約にだけ依存し、相互 import・上位 package・実装を参照しません。共通部分は下位へ移します。
- 公開契約は再 export を含め `__all__` に載せ、追加・改名時は import テストを更新します。

## 禁止事項

契約モジュールにアルゴリズム、I/O、環境・プロセス制御や、別名による重複定義を置きません。広い `Any` を一般 domain に持ち込まず、実装一つで差替えもない場合は抽象を増やしません。

## 例外

- `TaskContext` のような runtime 境界で構造が広く開くものは `TypeAlias = dict[str, Any]` を許可します。ただし package をまたぐ一般契約へ昇格させてはなりません。
- 外部ライブラリの structural typing に合わせるための最小限の `Protocol` は許可します。ただし public API へ露出させる場合は `__all__` とテストを付けなければなりません。
