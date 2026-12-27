<!--
@dependency-start
contract policy
responsibility Documents C++ コーディング規約 for this repository.
upstream design ./DOCSTRING_GUIDE.md owns semantic Docstring clauses and sparse projection traces
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy for C++ implementations
@dependency-end
-->

# C++ コーディング規約

layout と build tree の正本は [cpp-build-layout.md](../design/cpp-build-layout.md) です。
数式、擬似コード、数値法、仕様境界を持つ C++ 実装では、実装前に [algorithm-implementation-boundary.md](../design/algorithm-implementation-boundary.md) の Boundary Map を固定します。

## 1. 基本方針

明確・簡潔な実装と、数値安定性・仮定の明示を優先します。template の基本は header-only。production path、consumer profile、target は [C++ build layout](../design/cpp-build-layout.md) の正本に従います。

## 1.1 Native project boundary

build/test は選択した [CMake graph](../design/cpp-build-layout.md#cmake-graph-profiles) の既存コマンドを使います。target や `add_subdirectory` は project owner が管理し、AgentCanon と cppdev の試験を derived project へ複製しません。

## 禁止事項

in-source build を禁止します。binary directory、production source/header と artifact 種別は selected profile と project owner の契約に従います。

## 2. 命名規則

- 型は `UpperCamelCase`、関数と変数は `lower_snake_case` とします。
- [命名規約](../rule/naming.md)に従い、名前空間と合わせて役割が分かる短い名前を使います。

### 名前空間

型・関数・定数を追加する前に、関連する宣言と呼び出し元を確認します。宣言と定義は、同じ責務を持つ既存の名前空間に揃えます。新しいモジュールにはプロジェクトの規約に沿った名前空間を設けます。

外からは `experiment::run(request)`、標準ライブラリは `std::string` のように修飾します。ヘッダーでは修飾名を使います。引数依存の名前探索が必要な場合は、関数内の `using std::swap;` のように対象を絞って呼び出します。

一つの実装ファイルだけで使う補助関数や型は、そのファイル内の無名名前空間に置きます。`main` はグローバルに置き、既存の公開 API・ABI が定める名前とリンケージを保ちます。

[C++ Core Guidelines の SF.7、SF.20–22](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#S-source) と [main の規定](https://eel.is/c++draft/basic.start.main) を参照してください。

## 3. 型と所有権

- 参照・ポインタの使い分けを明示し、所有権をコメントで説明します。
- `const` を適切に付け、意図しない変更を防ぎます。

## 3.5 Header-Only Rule

- template 既定では C++ 実装を持ちません。派生 repo で C++ を追加する場合、
  `root-aggregate` profile では `include/<project>/*.hpp` を既定にします。
- focused helper、policy class、FFI binding helper、shape/stride 変換、artifact loader helper は header-only にします。
- `root-aggregate` profile の `src/` に `.cc` / `.cpp` を置くのは、compile time、link time、ODR、
  外部 library 事情で header-only が不適切だと説明できる場合だけにします。
- `src/` を使うときは、なぜ header-only では駄目かを設計文書か change note に残します。

## 4. コメント

実装が担う式、前提、state、近似、数値安定性、guard と alternate route を [Boundary Map](../design/algorithm-implementation-boundary.md#boundary-map) に対応させます。

### Docstring / native documentation projection

[Docstring の意味契約](DOCSTRING_GUIDE.md)を Doxygen 互換の宣言/header 形式に投影し、責務と型・署名から読めない意味だけ記載します。`@param`、`@return`、`@throws` は必要時のみ。target と header/source anchor は [build layout](../design/cpp-build-layout.md) を参照します。

## 4.5 数値リテラル

[マジックナンバー規約](common/01_principles.md)に従い、分離できる値は `constexpr`/typed config/API 引数へ。普遍的な符号・倍数以外を直接置く必要があれば `// NOLINT(readability-magic-numbers)` と根拠を示します。

C++ source/header 変更は `run-clang-tidy.py -p <module-build-dir> <source>` を、選択した構成の実 binary dir で実行します。-p は compile database の位置だけを指定し、database は project owner が更新します。project `.clang-tidy` を検出し、独自設定は `-config-file=<path>` を使います。AgentCanon 自体の変更で CMake/database/symlink を作りません。

## 5. テスト

- bounded かつ決定的な入力で検証します。
- 期待結果が分かるケース（対角行列、既知解など）を優先します。
- `jax.export` と C++ をつなぐ変更では、project-local smoke target を追加し、少なくとも
  `python3 -m pytest -q tests/bootstrap/jax_export_stack_smoke.py` と
  `cmake --build <selected-build-dir> --target <project-cpp-smoke-target>` を通します。

## 6. 再利用

- 再利用する local install tree は選択した project profile の install prefix に置きます。
- optional な local `jax.export` artifact は project-local `.state/<project>/jax-export/<profile>/` のように用途名を含む path に置きます。
- `docker/Dockerfile`、`pyproject.toml` の selected extras、project CMake entrypoint、optional
  `jax/jaxlib` version、calling convention が変わったら、必要な extras を選択した container
  boundary で project owner の configure command から rebuild します。
