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

## Reader Map

[Verifier wrapper](../runners/pre_review.sh) selects the [Python gate](../checks/run_python_quality_checks.sh); the gate owns the Python check list.

## Entry Contract

The wrapper runs the shared gate and optionally writes external verification evidence. Update the gate for check behavior and this guide for report behavior.

## Commands

```bash
bash tools/validation/ci/runners/pre_review.sh [--quick]
bash tools/validation/ci/checks/run_python_quality_checks.sh
```

Quick uses pytest/BasedPyright without Ruff; full uses the checked-in docstring/magic-value overlays. Explicit selected Docstring review: `ruff check --config tools/validation/code/config/ruff-docstrings.toml --select D <repo-relative.py>` (D213). Ruff failure there affects the explicit review, not shared PR correctness.

`check_agent_canon_pr.sh` validates shared surfaces, not a second project gate. Derived parent workflows own project lint/type/tests via `make ci` and marker `AGENT_CANON_PR_PROJECT_QUALITY=delegated` / `parent_ci`, independent of job name. Standalone uses existing static gates and does not invoke `run_all_checks.sh`.

## Report Evidence

If requested, set `AGENT_REPORT_DIR` below the external runtime. The wrapper writes `verification.txt` with start/end, workspace root, `python_quality=pass|fail` and final status.

## Validation

Run `bash -n` on the changed wrapper/gate when changing shell code.
