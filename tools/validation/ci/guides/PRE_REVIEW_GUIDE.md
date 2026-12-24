# pre_review.sh Guide
<!--
@dependency-start
contract tool
responsibility Documents the verifier pre-review entrypoint for this repository.
upstream design ../../../README.md shared automation index
upstream implementation ../runners/pre_review.sh verifier entrypoint
upstream implementation ../checks/run_python_quality_checks.sh shared Python quality gate
upstream implementation ../../code/config/ruff-docstrings.toml owns the native Docstring lint overlay
@dependency-end
-->

## Validation

Use the owning project's CI (`make ci` if declared). Standalone AgentCanon
uses its existing Actions workflows. Select the relevant native check for
the changed guarantee: `pytest`, BasedPyright, Ruff, Markdown lint,
`actionlint` or `zizmor`.

For explicit Docstring review, use the checked-in overlay:
`ruff check --config tools/validation/code/config/ruff-docstrings.toml --select D <repo-relative.py>`.

The existing wrapper commands remain available to explicit callers; they are
not required for normal project validation. Report the selected command output
and unresolved findings without a separate shared-gate receipt.
