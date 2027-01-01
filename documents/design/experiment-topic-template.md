<!--
@dependency-start
contract design
responsibility Defines the single-source experiment topic template, materialization route, compact module boundary, and raw/summary run layout.
upstream design ../experiments/experiment-registry.md describes project-owned experiment identity
upstream design ../experiments/result-log-retention-and-visualization.md owns result retention classes
upstream design ./experiment_runner.md owns runner and experiment-side execution responsibilities
downstream implementation ../../templates/experiments/_template/run.py owns run aggregation and summary publication
downstream implementation ../../templates/experiments/_template/cases.py owns case models and execution
downstream implementation ../../templates/experiments/_template/visualization.py owns visualization status
downstream implementation ../../templates/experiments/_cpp_template/topic.cpp owns the native target extension point
downstream implementation ../../templates/experiments/_cpp_template/run.py owns bounded native launch and raw readback
downstream implementation ../../templates/experiments/_cpp_template/optional/cases.py owns the selected native CaseSpec field model
downstream implementation ../../templates/experiments/_cpp_template/visualization.py owns the native topic visualization extension point
downstream implementation ../../documents/contracts/template-bundle-manifest.toml exports both package sources
downstream implementation ../../agents/skills/experiment-lifecycle.md exposes topic preparation
downstream implementation ../../tests/tools/test_experiment_template_contracts.py validates materialized behavior
@dependency-end
-->

# Experiment topic template design

## Target structure

正式実験の問いと実行入口は `experiments/<topic>/` に置きます。
[Python](../../templates/experiments/_template/) と [C++](../../templates/experiments/_cpp_template/) の各パッケージに実物があります。

## Module responsibility

Python では `cases.py` が実験固有の計算、`run.py` が実行と結果の保存、`visualization.py` が図の作成を担います。
C++ は `topic.cpp` に計算を置きます。共通の実行機能にはプロジェクトの [runner](experiment_runner.md) を使います。

## Run layout

`EXPERIMENT_RUN_DIR` が実行先です。Python のひな型では `EXPERIMENT_RAW_DIR` が `raw/`、
`EXPERIMENT_SUMMARY_DIR` が `summary/` を指します。
`summary.json` と `cases.jsonl` は集計とケース別の結果です。
`artifact-manifest.json` は成果物の識別情報を持ちます。
実行失敗と依頼された描画の状態はそれぞれの記録から確認できます。
[出力と保管](../experiments/result-log-retention-and-visualization.md)は実行単位で扱います。

## Materialization

プロジェクトのひな型を優先し、新規作成時は該当する言語のパッケージを未使用のディレクトリにコピーします。
既存のディレクトリとシンボリックリンクを保ちます。

C++ では[ビルド構成](cpp-build-layout.md)に合わせて `cmake/consumer-local.CMakeLists.txt` を
トピック直下の `CMakeLists.txt` にするか、ルートから `cmake/root-aggregate.registration.cmake` を読み込みます。
複数ケースを組み立てる場合は `optional/cases.py` が使えます。

## Failure semantics

ひな型は準備中、実行不能、実行時の失敗を区別し、診断に必要な結果を保ちます。
研究上の採否は[実験結果の解釈](../experiments/experiment-critical-review.md)で決まります。
