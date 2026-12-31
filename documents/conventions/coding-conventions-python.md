<!--
@dependency-start
contract policy
responsibility Documents Python コーディング規約 for this repository.
upstream design ./DOCSTRING_GUIDE.md defines the information callers need
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy for Python implementations
downstream design ./object-oriented-design.md general OOP policy for Python class decisions
@dependency-end
-->

# Python コーディング規約

## 公開面

パッケージの公開名は `__init__.py` の `__all__` で定義します。内部名には先頭に `_` を付けます。
インポートは利用する名前を明示し、パッケージで再公開する名前は `__all__` に揃えます。

モジュールと関数は `snake_case`、クラスは `PascalCase` で、[利用側から区別できる名前](../rule/naming.md)にします。
依存関係が許す範囲で、公開 API から実装を追える順に定義します。
公開 API の意味は [Docstring](DOCSTRING_GUIDE.md#semantic-contract) に、実装上の判断は[コメント](common/03_comments.md)に記します。

## 型と設定

公開関数の引数と戻り値には具体的な型を付けます。外部データは `object` などで受け、入口で検証して内部の型に変換します。
結果を左右する設定も入口で解決し、内部の処理には解決済みの値を渡します。
型チェッカーが表せない保証に依存する箇所では、その保証が成り立つ理由を局所に示します。

[共有する型](object-oriented-design.md)は利用側が共通に参照できる層に置き、個別の実装への依存を避けます。
数値計算は[数式との対応](../design/algorithm-implementation-boundary.md)と、該当する場合は [JAX の規約](python/15_jax_rules.md)に従います。

## 型検査

プロジェクトの型検査設定を使います。AgentCanon の [BasedPyright 設定](../../tools/validation/code/config/basedpyright-explicit-any.json)は
`reportExplicitAny` を有効にしています。エディタだけでインポートに失敗する場合は、CLI と同じインタープリターを選びます。
