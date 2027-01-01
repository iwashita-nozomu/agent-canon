# <Experiment topic>

Implement `experiment::run(const experiment::Request&)` in `topic.cpp`.
Select the CMake profile matching the consumer: `cmake/consumer-local.CMakeLists.txt`
or the existing root CMake manifest's aggregate registration.

The built native target accepts `--config PATH` and optional `--case-id ID`.
The project's Make/Compose or scheduler calls the target directly. Save the
result through the project's normal output route under `result/<run-id>/`;
capture stdout and stderr together when a log is needed. Record the actual
command and conditions in the report.
