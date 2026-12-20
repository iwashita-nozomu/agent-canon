<!--
@dependency-start
contract template
responsibility Owns materializable code and Docstring examples for derived repositories.
upstream design ../../documents/rule/README.md filename, placement, and Japanese human-facing language rules.
upstream design ../../documents/conventions/DOCSTRING_GUIDE.md semantic Docstring contract.
upstream design ../README.md centralized template index and canonical source boundary.
downstream implementation ./python/docstring_template.py parse-valid module/class/function example.
downstream implementation ./cpp/include/agent_canon_template/status.hpp minimal C++ interface template.
downstream implementation ./cpp/src/status.cpp matching C++ implementation template.
@dependency-end
-->

# Code Templates

コードとコマンドは英語、人が読む説明は日本語です。

## Reader Map

下表から source を選びます。展開後の実装・依存・資源・保持は派生先の責務です。

## Source Index

| 追跡ファイル | 用途 |
| --- | --- |
| `python/docstring_template.py` | Docstring・状態・型境界の例 |
| `cpp/include/agent_canon_template/status.hpp` と `cpp/src/status.cpp` | C++ のインターフェースと実装の例 |

## Materialization Contract

承認済みソースの確定したコミットから、上表の固定パスだけを読みます。

```bash
git -C "$SOURCE" show "$SOURCE_COMMIT:templates/code/python/docstring_template.py"
```

取得内容を確認してから、派生先の新しい許可済みパスへコピーし、元のソースは変更しません。
担当、状態、型、単位・形状、例外、副作用は派生先の契約に合わせます。
Python は `python -m py_compile` と D213、C++ は派生先の configure/build/test で確認します。
CMake の入口やターゲットはこの様式に含めません。

## Adaptation Boundary

`ExampleState`・`build_example_state()` の条件は説明用です。所有者・読者・検証・更新周期が異なる場合だけ様式を分けます。
