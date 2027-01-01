<!--
@dependency-start
contract policy
responsibility Defines the language-neutral semantic Docstring contract, its canonical template skeleton, and its language projection trace.
upstream design ../rule/README.md document filename, placement, and language rules
upstream design ../design/cpp-build-layout.md selects derived-repo native C++ target identities and build layout
upstream design ../../agents/skills/catalog.yaml selects the OOP/type-design capability owner
upstream design ../../agents/skills/skill-dependencies.yaml selects reviewer prerequisite and dependency order
downstream implementation ../../templates/README.md indexes template projection consumers and sparse Docstring boundaries
downstream design ./coding-conventions-python.md projects the contract into Python docstring syntax and public-surface rules
downstream design ./coding-conventions-cpp.md projects the contract into C++ documentation syntax and native-boundary rules
downstream implementation ../../templates/experiments/_template/run.py projects the contract into the Python code template
downstream implementation ../../templates/experiments/_template/cases.py projects the contract into the Python module template
downstream design ../../agents/skills/python-review.md routes explicit Docstring review and semantic projection when selected
downstream design ../../agents/skills/cpp-review.md reviews C++ semantic projection when its changed-surface route is selected
downstream design ../../agents/skills/oop-type-design.md selects language-neutral responsibility and type boundaries before projection
@dependency-end
-->

# Docstring Semantic Contract

## Semantic contract

呼び出し側が知る必要のある動作を一文で示します。型や名前から読み取れない情報に絞ります。
例えばバッファを借りる API では、呼び出し側がいつまで元の領域を保持するかが重要です。

記法と配置は [Python](coding-conventions-python.md) と [C++](coding-conventions-cpp.md) の規約に従います。
実装を選んだ理由は[該当するコードの近く](common/03_comments.md)に置きます。

## Python の書式

Docstring の書式確認にはプロジェクトの [Ruff 設定](../../tools/validation/code/config/ruff-docstrings.toml)を使います。

```bash
ruff check --config tools/validation/code/config/ruff-docstrings.toml --select D <repo-relative.py>
```
