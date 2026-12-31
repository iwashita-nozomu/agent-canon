<!--
@dependency-start
contract template
responsibility Provides the canonical planning and provenance README for an experiment topic.
upstream design ../../../documents/experiments/README.md experiment directory and registry route.
upstream design ../../../documents/design/experiment-topic-template.md single-source topic scaffold and result layout.
upstream design ../../../documents/operations/annex.md pointer/payload boundary and native annex operation readback.
upstream implementation ../../../tools/runtime/dispatch/agent-canon/src/annex_retention.rs explicit raw retention owner.
downstream implementation ./provenance.toml records machine-readable plan and provenance.
downstream implementation ./run.py provides the runnable topic scaffold and atomic summary publication.
@dependency-end
-->

# <Experiment topic>

この実験で何を知りたいか、結果がどの判断に使われるかを記します。

## Reader Map

実験条件は `provenance.toml` と `config.yaml`、実装は `cases.py`、図の生成は `visualization.py` が担当します。

## 実行契約

プロジェクトの実行環境から `EXPERIMENT_RUN_DIR` を指定して `run.py` を起動します。複数の構成を使う場合は `EXPERIMENT_VARIANT` で区別します。

`result/<run-id>/raw/` に生データ、`summary/` に要約と再現用の記録を保存します。結果の保持・移送にはプロジェクトの規約を使います。
