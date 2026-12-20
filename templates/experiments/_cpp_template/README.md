# <topic>

The C++ executable owns computation. `run.py` launches it and writes stdout to the managed raw directory; it neither builds nor computes.

The registry stays `draft`. The consumer defines `experiment::run(const experiment::Request&)` in `topic.cpp`, already included by the selected target.
The request carries the config path and optional case ID. The consumer owns input/output formats; generation alone is not a build, run, or result.

The selected CMake profile is `<cmake-profile>`:

- `consumer-local` generates this topic's `CMakeLists.txt` for the consumer's
  existing individual-manifest build route.
- `root-aggregate` generates `cmake-registration.cmake`, which the project
  CMake owner may include from the existing root manifest. The topic does not
  become a second project entrypoint.

Set `EXPERIMENT_EXECUTABLE` to the built binary and run with `config.yaml` through the consumer's existing command. Its CMake owner selects configure/build commands and the binary directory.

Use `--multi-case` only for real cases: the added `cases.py` validates a non-empty `cases` list and passes IDs to the same executable. No Python worker or example case is added.

`visualization.py` reads the raw native output files and can render them as a
static HTML file after a run. It does not launch the executable or select
configuration.
