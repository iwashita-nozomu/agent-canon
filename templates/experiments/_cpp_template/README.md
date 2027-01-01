# <topic>

This C++-first package leaves numerical and data-processing work to the native
consumer. `run.py` launches the built executable and copies its stdout to the
raw result directory. It does not build the target or provide a Python fallback.

The consumer implements `experiment::run(const experiment::Request&)` in
`topic.cpp`. The request carries `--config PATH` and an optional `--case-id ID`.
The project CMake owner selects either `cmake/consumer-local.CMakeLists.txt`
for a topic `CMakeLists.txt`, or `cmake/root-aggregate.registration.cmake` for
the existing root manifest. That owner also chooses configure/build commands.

Set `EXPERIMENT_EXECUTABLE` to the built target path, or make the target
available on `PATH`. The existing run owner supplies `EXPERIMENT_RAW_DIR`.
Run through the project's command with `config.yaml`.

The default is one native invocation and no `cases.py`. Use `--multi-case` only
when the topic has real case inputs. That mode validates a non-empty `cases`
list and sends each case identity to the same native executable. Implement
`visualization.py` when figures are needed. Keep native stdout as raw evidence
and link to it from reports instead of copying it.
