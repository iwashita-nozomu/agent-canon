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

この文書は、AgentCanon を利用する project の C++ production source と consumer
target の owner boundary を定義します。AgentCanon 自身へ C++ CMake project を要求したり、
すべての consumer に同一の root layout を強制したりしません。

## Owner axes

#797 の `O(path)` は production source/header/helper、#802 の `G(manifest)` は CMake entrypoint と consumer targets の責務です。選択 profile で接続しても、一方の変更を他方の移行・check の根拠としません。CTest、run/result はそれぞれの owner が扱います。

## C++ production path

root-aggregate の production header/implementation は project root の `include/` / `src/`。実際に複数 manifest が共有する helper のみ `cmake/` に置き、target registry や実験 protocol を持たせません。固定 `cpp/` は追加せず、既存 consumer layout をこの文書だけで変更しません。

## CMake graph profiles

- `root-aggregate`: 既存 root `CMakeLists.txt` が production と実在 test/experiment を単一 graph に登録。source/install/export は project-owned。root CMake の強制・一律削除はしません。
- `consumer-local`: `tests/cpp/<test-id>/CMakeLists.txt` / `experiments/<topic>/CMakeLists.txt` を個別 configure。他 graph や互換 root entrypoint を持ちません。

選択は既存の project build owner。directory 形状で推測せず、registry・新 flag・自動判定は追加しません。

## Build and test ownership

選択した CMake profile の既存 configure/build/test を使います。target、build dir、install prefix、CTest は project-owned で、共通の名前・配置を強制しません。shared production target の参照は project が管理し、file list や target identity を各 consumer に複製しません。変更した graph だけを検証し、実験 run/result は [Experiment boundary](#experiment-boundary) に従います。

## Profile selection and review

選択 reviewer は canonical entrypoint、production target、consumer manifest と実コマンドを確認します。repository path の存在・kind は `documents/structure/repo-structure-contract.toml` の所管であり、CMake profile の選択や追加 admission gate を担いません。

## Experiment boundary

CMake は target build まで。run/config/result/report/retention は既存 lifecycle と artifact owner。選択 owner が [template の CMake 断片](experiment-topic-template.md#materialization)を使い、`<topic>.cpp` の CLI request/result 境界で `experiment::run(const experiment::Request&)` を実装します。別実装ファイルは selected target に追加。domain schema・計算・decode・metric は consumer、#866 の既存 package/materializer を使います。

## Scope and evidence

native build/test の証拠は実 consumer 側が記録します。AgentCanon source の記述変更で実行済みとはしません。
