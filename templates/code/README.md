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

この directory は、派生 repo が materialize して利用する code template の唯一の source owner です。
field name、command、code identifier は機械的な安定性のため英語を保ちますが、人が読む説明と
Docstring の意味契約は日本語で記述します。

## Reader Map

- purpose: 責務境界、状態 invariant、型、Docstring、side effect、所有権を実装へ移す。
- intended reader and decision: 実装者と reviewer が、どの template をどこへ materialize するか決める。
- what this directory contains: Python Docstring と C++ interface/implementation の code templates、その取得契約。
- canonical source: `templates/code/`。
- generated or local surface: 派生 repo の `python/`、または consumer owner が選ぶ `include/` / `src/`。
- owner and responsibility boundary: code template は例示の型・Docstring・局所 invariant を所有し、
  project-specific domain logic、依存、resource allocation、artifact retention は所有しない。
- validation/readback: 確定した Git source、生成先の byte/path readback、Python parse/D213、必要な consumer-native build/test。
- lifecycle: materialize 後は派生 repo owner が domain adaptation、review、cleanup を管理する。

## Source Index

| 追跡ファイル | 用途 |
| --- | --- |
| `python/docstring_template.py` | Docstring・状態・型境界の例 |
| `cpp/include/agent_canon_template/status.hpp` と `cpp/src/status.cpp` | C++ インターフェースと実装の例 |

## Materialization Contract

承認済みソースの確定したコミットの固定パスから内容を取得します。

```bash
git -C "$SOURCE" show "$SOURCE_COMMIT:templates/code/python/docstring_template.py"
```

取得内容を確認し、派生先の許可済みパスへコピーします。状態、型、単位・形状、
例外、副作用は派生先の契約に合わせ、Python は `py_compile` と D213、C++ は
派生先の configure/build/test で確認します。CMake の入口やターゲットは含めません。

## Adaptation Boundary

- `ExampleState` は immutable state と非空値 invariant の具体例です。
- `build_example_state()` は units/shapes を受け取り、型境界を越えた値を検証します。
- C++ status pair は consumer が root `include/` / `src/` 等の production paths と CMake graph profile を選ぶ際の minimal compile/link surface です。
- domain algorithm、network/file/device side effect、並列 resource、test oracle は利用 repo が所有します。
- 新しい責務、reader、validation route、update cadence が発生した場合だけ別 template owner を設計します。
