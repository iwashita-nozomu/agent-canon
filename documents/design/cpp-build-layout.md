<!--
@dependency-start
contract design
responsibility Defines C++ production path ownership and the consumer-owned CMake graph profiles.
upstream design ../conventions/coding-conventions-cpp.md C++ source and header conventions
upstream design ../conventions/coding-conventions-project.md project layout ownership
upstream design ../conventions/coding-conventions-testing.md test source and execution ownership
upstream design ../experiments/experiment-registry.md project experiment identity and execution
upstream design ../experiments/result-log-retention-and-visualization.md result and retention ownership
upstream design ../structure/repo-structure-contract.toml repository path-existence profiles, not CMake graph selection
downstream design ../../agents/skills/cpp-review.md owns selected project-native C++ review
downstream design ../../agents/skills/refactor-loop.md consumes the selected path and graph boundary
@dependency-end
-->

# C++ Build Layout

C++ のソースと公開ヘッダーは、プロジェクトが定めるターゲットに置きます。
既存のライブラリを使う側はそのターゲットを参照します。ビルド成果物はソースツリーの外で管理します。

## CMake graph profiles

- `root-aggregate` ではルートの `CMakeLists.txt` が共通ターゲットと利用側をまとめて構成します。
- `consumer-local` では対象のテストや実験の `CMakeLists.txt` が必要な範囲を構成します。

ビルド先、CTest の登録、インストール先は採用した構成に従います。
[実験トピックの作成](experiment-topic-template.md#materialization)と[実行](../experiments/experiment-registry.md)はプロジェクト側の入口を使います。
