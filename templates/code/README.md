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
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/code_template_rendering.rs native code-template renderer/readback route.
@dependency-end
-->

# Code Templates

コードとコマンドは英語、人が読む説明は日本語です。

## Reader Map

下表から source を選びます。展開後の実装・依存・資源・保持は派生先の責務です。

## Source Index

| source | responsibility | materialization / renderer route |
| --- | --- | --- |
| `python/docstring_template.py` | module/class/function Docstring と具体的な state/type boundary の例 | `tools/bin/agent-canon render-code-template --root <agent-canon-source> python/docstring_template.py` または source copy |
| `cpp/include/agent_canon_template/status.hpp` + `cpp/src/status.cpp` | one interface/implementation pair for a consumer-selected production path | `tools/bin/agent-canon render-code-template --root <agent-canon-source> cpp/include/agent_canon_template/status.hpp` and `tools/bin/agent-canon render-code-template --root <agent-canon-source> cpp/src/status.cpp`; consumer chooses `include/` and `src/` destinations |

## Materialization Contract

1. source を変更せず、派生 repo の責務に合わせた新しい destination へ copy する。
1. Python templates は `python -m py_compile` と D213 checker を copy 前後で実行する。C++ source は選択 consumer graph から configure/build/test し、この template は CMake entrypoint や target を追加しない。
1. owner、invariant/state、Args の units/shapes、Returns、Raises、side effects、ownership を
   domain-specific な値へ置換し、例示のまま成功扱いにしない。
1. renderer を使った場合は rendered source と destination の path/sha256 を read back する。

```bash
tools/bin/agent-canon render-code-template --root <agent-canon-source> python/docstring_template.py \
  > python/docstring_template.py
```

## Adaptation Boundary

`ExampleState`・`build_example_state()` の条件は説明用です。所有者・読者・検証・更新周期が異なる場合だけ様式を分けます。
