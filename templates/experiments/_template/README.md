<!--
@dependency-start
contract template
responsibility Provides the reader-facing experiment topic entrypoint.
upstream design ../../../documents/design/experiment-topic-template.md topic layout
downstream implementation ./config.yaml experiment settings
downstream implementation ./run.py direct computation example
@dependency-end
-->

# <Experiment topic>

State the question, method and comparison.

Replace `run.py` and `config.yaml` with the actual experiment and inputs (the example uses JSON-compatible YAML). Use
the project's normal execution command; the example is `python run.py`.

Keep the output under `result/<run-id>/` and the adopted result's reproducibility
information in its existing report. Redirect stdout and stderr to a single log
when needed. Add a figure script when there is a figure to create.
