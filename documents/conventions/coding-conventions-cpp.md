<!--
@dependency-start
contract policy
responsibility Documents C++ コーディング規約 for this repository.
upstream design ./DOCSTRING_GUIDE.md owns semantic Docstring clauses and sparse projection traces
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy for C++ implementations
@dependency-end
-->

# C++ コーディング規約

メモリ安全性を優先し、公開契約を型で表します。数値計算は[根拠となる式](../design/algorithm-implementation-boundary.md#boundary-map)に合わせます。

## 命名

- 型は `UpperCamelCase`、関数と変数は `lower_snake_case` とします。
- [命名規約](../rule/naming.md)に従い、名前空間と合わせて役割が分かる短い名前を使います。

### 名前空間

型・関数・定数を追加する前に、関連する宣言と呼び出し元を確認します。宣言と定義は、同じ責務を持つ既存の名前空間に揃えます。新しいモジュールにはプロジェクトの規約に沿った名前空間を設けます。

外からは `experiment::run(request)`、標準ライブラリは `std::string` のように修飾します。ヘッダーでは修飾名を使います。引数依存の名前探索が必要な場合は、関数内の `using std::swap;` のように対象を絞って呼び出します。

一つの実装ファイルだけで使う補助関数や型は、そのファイル内の無名名前空間に置きます。`main` はグローバルに置き、既存の公開 API・ABI が定める名前とリンケージを保ちます。

[C++ Core Guidelines の SF.7、SF.20–22](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#S-source) と [main の規定](https://eel.is/c++draft/basic.start.main) を参照してください。

## 型と所有権

所有権と寿命を型とスコープで表し、読み取り専用の参照には `const` を使います。
利用側が知る必要のある意味は [Doxygen 形式の説明](DOCSTRING_GUIDE.md)、実装の理由は[コメント](common/03_comments.md)に置きます。
[数値リテラル](common/01_principles.md)は式や仕様との対応が分かるようにします。

## 配置と検証

[プロジェクトの CMake 構成](../design/cpp-build-layout.md#cmake-graph-profiles)がヘッダー、実装、ビルド先を定めます。
`clang-tidy` はその構成のコンパイルデータベースを使います。
[テスト](coding-conventions-testing.md#3-unit-test-contract)では、既知解など実装から独立した値で対象の性質を判定します。
