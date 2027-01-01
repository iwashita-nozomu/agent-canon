<!--
@dependency-start
contract design
responsibility Defines the single-source experiment topic template, materialization route, compact module boundary, and result layout.
upstream design ../experiments/experiment-registry.md describes project-owned experiment identity
upstream design ../experiments/result-log-retention-and-visualization.md owns result retention classes
upstream design ./experiment_runner.md owns runner and experiment-side execution responsibilities
downstream implementation ../../templates/experiments/_template/run.py provides direct calculation example
downstream implementation ../../templates/experiments/_cpp_template/topic.cpp owns the native target extension point
downstream implementation ../../documents/contracts/template-bundle-manifest.toml exports both package sources
downstream implementation ../../agents/skills/experiment-lifecycle.md exposes topic preparation
@dependency-end
-->

# Experiment topic template design

正式実験は `experiments/<topic>/` に置き、README、実行コード、必要な設定、`result/<run-id>/`、
`report/` を使います。[Python](../../templates/experiments/_template/) と
[C++](../../templates/experiments/_cpp_template/) のひな型があります。

## Module responsibility

計算を実験コードに置き、実行はプロジェクトの [runner](experiment_runner.md) に任せます。
[再現資料と結果の保管](../experiments/result-log-retention-and-visualization.md) に従い、
必要な出力を保存します。

## Materialization

プロジェクトのひな型を優先し、該当する言語のパッケージを未使用のディレクトリにコピーします。
C++ は[ビルド構成](cpp-build-layout.md)に合わせて `cmake/consumer-local.CMakeLists.txt` を
トピック直下の `CMakeLists.txt` にするか、既存ルートの CMake 定義に登録します。
