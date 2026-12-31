<!--
@dependency-start
contract template
responsibility Provides the reader-facing experiment topic entrypoint.
upstream design ../../../documents/experiments/README.md experiment directory and registry
upstream design ../../../documents/design/experiment-topic-template.md topic layout and run contract
upstream design ../../../documents/operations/annex.md archive pointer/payload boundary
upstream implementation ../../../tools/runtime/dispatch/agent-canon/src/annex_retention.rs explicit raw retention owner
downstream implementation ./config.yaml experiment settings
downstream implementation ./provenance.toml experiment and run provenance
downstream implementation ./cases.py case model and execution
downstream implementation ./run.py run summary publication
downstream implementation ./visualization.py optional figures
@dependency-end
-->

# <Experiment topic>

State the question and what decision the result informs.

## Files

`config.yaml` holds experiment settings, `provenance.toml` holds the plan and
run record, `cases.py` owns cases and execution, and `visualization.py` owns
figures.

## Run and results

The project runner sets `EXPERIMENT_RUN_DIR`. Set `EXPERIMENT_VARIANT` when
recording a named variant. The template writes producer output under `raw/`
and machine-readable records and snapshots under `summary/`. Apply the
project's result-retention policy to retained artifacts.
