<!--
@dependency-start
contract design
responsibility Defines C++ production path ownership and the consumer-owned CMake graph profiles.
upstream design ../conventions/coding-conventions-cpp.md C++ source and header conventions
upstream design ../conventions/coding-conventions-project.md project layout ownership
upstream design ../conventions/coding-conventions-testing.md test source and execution ownership
upstream design ../experiments/experiment-registry.md managed experiment identity and execution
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

この設計では、二つの独立した判断を分けます。

| Issue / axis | Owns | Does not own |
| --- | --- | --- |
| #797: production source path `O(path)` | public header、production source、必要時の shared CMake helper の consumer path | CMake manifest topology、CTest registration、experiment run/result |
| #802: target graph `G(manifest)` | 選択された CMake entrypoint と、その configure graph に属する consumer targets | production file relocation、experiment execution/retention |

選択された layout profile の中で `O(path)` と `G(manifest)` は接続しますが、
片方を変えただけで他方の移行や checker を要求しません。

## C++ production path

root-aggregate の production header/implementation は project root の `include/` / `src/`。実際に複数 manifest が共有する helper のみ `cmake/` に置き、target registry や実験 protocol を持たせません。固定 `cpp/` は追加せず、既存 consumer layout をこの文書だけで変更しません。

## CMake graph profiles

一つの consumer project は、その既存 project/build owner がどちらか一方を選択します。
profile identity は consumer の既存 CMake/design surface に属し、この文書は新しい
profile registry、command flag、path-shape autodetection を追加しません。

| Profile | Entrypoint and graph | Consumer ownership |
| --- | --- | --- |
| `root-aggregate` | Project root の `CMakeLists.txt` が project identity と production target を所有し、存在する test/experiment consumers を同じ configure graph に登録する | Production source path と install/export は project owner が決定する。現在の root-CMake consumer が有効な layout であり、root CMake を一律に削除しません |
| `consumer-local` | 選択された test または experiment の manifest を個別に configure し、他 consumer の graph に依存しません | `tests/cpp/<test-id>/CMakeLists.txt` と `experiments/<topic>/CMakeLists.txt` が各 consumer target を所有します。root aggregate を compatibility entrypoint として併置しません |

`root-aggregate` は root CMake がある consumer で使える profile であり、すべての
consumer にその entrypoint を要求する規則ではありません。`consumer-local` は明示的に
選択された project layout であり、directory shape だけから要求したり自動選択したり
しません。profile が consumer 側で決まっていない場合、AgentCanon は別 profile を
推測・生成・強制せず、その consumer の build owner が判断します。

## Build and test ownership

選択した CMake profile の既存 configure/build/test を使います。target、build dir、install prefix、CTest は project-owned で、共通の名前・配置を強制しません。shared production target の参照は project が管理し、file list や target identity を各 consumer に複製しません。変更した graph だけを検証し、実験 run/result は [Experiment boundary](#experiment-boundary) に従います。

## Profile selection and review

選択 reviewer は canonical entrypoint、production target、consumer manifest と実コマンドを確認します。repository path の存在・kind は `documents/structure/repo-structure-contract.toml` の所管であり、CMake profile の選択や追加 admission gate を担いません。

## Experiment boundary

CMake は選択された native experiment target を build するまでを所有します。native
executable の launch、run identity、config snapshot、raw/summary result、report、retention は
既存 experiment lifecycle と artifact owners が所有します。`#866` は C++ experiment
package と既存 materializer の境界を別途所有し、この文書は新しい template client を
追加しません。

owner が local/aggregate を選択し、[template の CMake 断片](experiment-topic-template.md#materialization)を採用します。

生成された`<topic>.cpp`は、`experiment::run(const experiment::Request&)`のrequest/result型とCLI
process boundaryを定義し、consumer-owned function definitionを呼び出します。両profileの初期targetはこの
source fileを含むため、consumerはfunction bodyを同じfileへ実装します。別source fileへ分ける場合は
selected CMake targetのownerがそのsourceを追加します。このcontractはconfigやdomain resultのschemaを
選ばず、数値処理、decode、metricsはconsumer implementationが所有します。

## Scope and evidence

native build/test の証拠は実 consumer 側が記録します。AgentCanon source の記述変更で実行済みとはしません。
