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

この directory は、派生 repo が materialize して利用する code template の唯一の source owner です。
field name、command、code identifier は機械的な安定性のため英語を保ちますが、人が読む説明と
Docstring の意味契約は日本語で記述します。

## Reader Map

実装者は下表で source を選び、派生先の責務に合わせて展開・検証します。
配布後のアルゴリズム、依存、資源、保持、cleanup は派生先が所有します。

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

`ExampleState` の非空・不変条件と `build_example_state()` の型・単位・形状は説明用です。
C++ は派生先が build graph と配置を選びます。所有者、読者、検証、更新周期が異なる場合だけ別の様式を設けます。
