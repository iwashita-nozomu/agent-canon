<!--
@dependency-start
contract design
responsibility Defines the single-source experiment topic template, materialization route, compact module boundary, and raw/summary run layout.
upstream design ../experiments/experiment-registry.md owns topic identity and registered execution
upstream design ../experiments/result-log-retention-and-visualization.md owns result retention classes
upstream design ./experiment_runner.md owns runner and experiment-side execution responsibilities
downstream implementation ../../templates/experiments/_template/run.py owns run aggregation and summary publication
downstream implementation ../../templates/experiments/_template/cases.py owns case models and execution
downstream implementation ../../templates/experiments/_template/visualization.py owns visualization status
downstream implementation ../../templates/experiments/_cpp_template/topic.cpp owns the native target extension point
downstream implementation ../../templates/experiments/_cpp_template/run.py owns bounded native launch and raw readback
downstream implementation ../../templates/experiments/_cpp_template/optional/cases.py owns the selected native CaseSpec field model
downstream implementation ../../templates/experiments/_cpp_template/visualization.py owns native raw-output rendering
downstream implementation ../../documents/contracts/template-bundle-manifest.toml exports both package sources
downstream implementation ../../agents/skills/experiment-lifecycle.md exposes topic preparation
downstream implementation ../../tests/tools/test_experiment_template_contracts.py validates materialized behavior
@dependency-end
-->

# Experiment topic template design

## 目的

選択した template source から topic と registry entry を作る契約です。Python は実行可能な managed scaffold、C++ は draft native package。研究 algorithm・metric・可視化の意味は consumer が実装します。

## Target structure

[Python package](../../templates/experiments/_template/)と [C++ package](../../templates/experiments/_cpp_template/) の source tree が唯一の copy source です。共通の README/provenance/config/run/visualization と report/result roots、Python の `cases.py`、C++ の `topic.cpp` と選択した CMake 断片を扱います。第二 source/copy/symlink/fallback は作りません。

C++ 固定一件は `cases.py` なし。複数 case を明示した時だけ `optional/cases.py` の `CaseSpec` 契約を materialize し、`run.py` が非空 config の各 case を同じ native target へ渡します。Python worker や例示 registry は生成しません。`topic.cpp` は config path と任意 case ID の `experiment::Request`、raw string を持つ `experiment::Result`、CLI 境界を定義し、consumer が `experiment::run(const experiment::Request&)` を実装します。registry の draft を build/run/研究結果の根拠に昇格させません。

## Clauses

ETC-001/005/008: one source for package files, README and provenance; materialize report/result roots, with no fallback files. ETC-002/003/004/006: keep case, run and visualization owners separate and [verify the raw/summary split](#run-layout). ETC-007: use the existing [lifecycle Skill](../../agents/skills/experiment-lifecycle.md). C++ uses the same registry with its selected project-owned CMake graph.

## Module responsibility

### `cases.py`

`CaseSpec` / `CaseResult` と相互制約、`CASES`、単一 worker、duration/failure と JSON-compatible record を所有。集約・書込み・可視化は所有しません。

### `run.py`

managed admission、run/raw/summary path、config/provenance、run state/summary/manifest、case orchestration と atomic text/JSON/JSONL、digest/identity readback を所有します。`artifact_schema.py`/`artifact_io.py` を分離しません。

### `visualization.py`

topic 固有 renderer と requested/blocked/success を所有。選択時だけ status JSON を atomically publish し、not requested は `summary.json` にのみ記録。既定で notebook を生成しません。

## Run layout

```text
experiments/<topic>/result/<run-id>/
├── raw/
│   └── <topic-produced raw result>
└── summary/
    ├── summary.json
    ├── cases.jsonl
    ├── artifact-manifest.json
    ├── config_snapshot.json
    ├── provenance_snapshot.toml
    ├── environment.json
    ├── visualization-status.json  # requested rendering only
    └── failure-evidence.json
```

`EXPERIMENT_RUN_DIR`はrun root、`EXPERIMENT_RAW_DIR`は`raw/`、`EXPERIMENT_SUMMARY_DIR`は
`summary/`を指す。topic workerにはraw directoryを渡し、compact aggregateはsummary directoryへ
publishする。managed runnerが所有するroot-level manifest/logはownerのまま維持できるが、topic-produced
artifactをrun rootへ追加しない。

registry/runnerのrequired eval artifactは`summary/summary.json`と`summary/cases.jsonl`を参照する。
旧root-level `summary.json` / `cases.jsonl`はfallbackにしない。

`summary/artifact-manifest.json` schema v2 は各fileのSHA-256、size、line count、device/inodeの識別子、
mtime/ctime（内容更新/属性変更時刻）を記録します。managed runnerは同じpathのfile identityとsnapshotが一致するときだけ
digestを`eval_manifest.json`と`artifact_manifest.json`で共有します。更新されたmanifestやsnapshotが
変わったfileは再読し、最終化中にeval digestとartifact digestが不一致ならrun finalizationを失敗させます。
manifestの書き込みに失敗した場合、outer `artifact_manifest.json` は公開しません。

plan の completion は question、observables、evidence targets、protocol、resource、入力・環境条件、
operational stop condition など実行に必要な宣言だけを対象にする。研究上の結果解釈、
案の採否、レビュー判断は topic / research owner の post-run artifact であり、runner の
開始・完了条件ではない。

## Materialization

1. 作業先の正本と書き込み範囲を確認します。project に scaffold があればそれを使います。
   なければ [template package](../../templates/README.md#experiment-copy-boundary) の該当言語だけを
   未使用の `experiments/<topic>/` にコピーし、README・設定・provenance の仮名を実験名など実値に置き換えます。
   既存ディレクトリや symlink は置き換えません。
2. C++ は project owner が既存の build 構成に合う CMake 断片を選び、
   `cmake/consumer-local.CMakeLists.txt` を topic-local `CMakeLists.txt` にするか、
   `cmake/root-aggregate.registration.cmake` を project の root manifest から読み込みます。
   `topic.cpp` に合わせて target/source 名を揃え、複数 case のときだけ `optional/cases.py` を採用します。
3. [registry](../experiments/experiment-registry.md#update-rule) に entry を追加し、topic と同じ差分で確認します。
   既存 registry の検査と project の標準 build/test を使います。

## Failure semantics

| failure | result |
| --- | --- |
| topic path exists without `--force`, or registry identity collides | existing target stateを保持してfail |
| incomplete config/provenance | summary state=`incomplete`、raw executionなし |
| Python case registry/worker failure | typed failed case、summary failure evidenceを保持 |
| C++ multi-case config is missing, empty, or invalid | case adapterがnative process起動前にfail |
| visualization unavailable/requested | status=`blocked`、run successへ昇格しない |
| summary atomic write/readback failure | old artifactを保持してnon-zero |
| raw/summary path escape | artifact publish前にreject |

## Validation

[package の実ファイル](#target-structure)と registry を照合します。C++ は selected CMake 入口一つ、single-case で `cases.py` 不在、multi-case は設定済み case と同一 target。source-free export は両 package を持ちます。旧 `templates/documents/experiment`、`case_model.py`、`case_execution.py`、`artifact_schema.py`、`artifact_io.py`、`visualize.ipynb`、root summary/cases fallback は置きません。

`python3 -m pytest -q tests/tools/test_experiment_template_contracts.py` と `cargo test --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml --test managed_experiment_native` は generated incomplete/success/failure、raw/summary の readback、atomic artifact/checksum と project 入口を検証します。

## DIC status

ETC-001..008 bind the selected template source, module owners, failures and validation. Retired files must not persist as compatibility imports, copies, symlinks or fallback results.
