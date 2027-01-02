# Experiment topic

State the question this experiment answers.

Implement `experiment::run(const experiment::Request&)` in `topic.cpp`.
The target uses the topic directory's name. For a local build, copy
`cmake/consumer-local.CMakeLists.txt` to `CMakeLists.txt`. An existing root
project can include `cmake/root-aggregate.registration.cmake` directly.

The executable passes optional `--config PATH` and `--case-id ID` values to
`run` as strings. An omitted option gives an empty string. The experiment
determines which inputs it needs and returns its result on stdout.

For a retained result, link the source revision and any inputs in the report
alongside the build and run commands.
