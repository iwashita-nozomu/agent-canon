#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Runs shared Python syntax and static quality checks for CI and pre-review gates.
# upstream design ../../../README.md shared automation index
# upstream design ../../../../documents/conventions/DOCSTRING_GUIDE.md explicit Docstring review convention
# downstream implementation ../runners/run_all_checks.sh calls this runner for Python checks
# downstream implementation ../runners/pre_review.sh calls this runner for pre-review
# @dependency-end
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

quick=0
for option in "$@"; do
  case "$option" in
    --quick) quick=1 ;;
    *) echo "Unknown option: $option" >&2; exit 1 ;;
  esac
done

# AgentCanon carries only consumer templates and tests. A consumer may also own python/.
if [[ -d python ]]; then
  tests=()
  if [[ -d tests ]]; then
    mapfile -d '' -t tests < <(find tests -type f \( -name 'test_*.py' -o -name '*_test.py' \) -print0 | sort -z)
  fi
  sources=(python "${tests[@]}")
else
  tests=(tests/agent_tools/test_artifact_identity.py)
  if [[ ! -f ${tests[0]} ]]; then
    echo "Missing selected AgentCanon Python test path: ${tests[0]}" >&2
    exit 1
  fi
  sources=("${tests[@]}")
fi
for dir in .codex/hooks tools python; do
  if [[ -d "$dir" ]]; then PYTHONPATH="$WORKSPACE_ROOT/$dir${PYTHONPATH:+:$PYTHONPATH}"; fi
done
export PYTHONPATH
export JAX_PLATFORMS="${JAX_PLATFORMS:-}" CUDA_VISIBLE_DEVICES="${CUDA_VISIBLE_DEVICES:-}"
export NVIDIA_VISIBLE_DEVICES="${NVIDIA_VISIBLE_DEVICES:-}"

config=tools/validation/code/config
if (( ${#tests[@]} )); then
  run_check pytest "${PYTHON_BIN:-python3}" -m pytest "${tests[@]}" -q --tb=short
else
  echo "PYTEST=skip reason=no_parent_owned_tests"
fi
run_check basedpyright basedpyright --project "$config/basedpyright-explicit-any.json" "${sources[@]}"
if (( quick )); then
  echo "RUFF=skip reason=quick_mode"
else
  run_check ruff ruff check --config "$config/ruff-docstrings.toml" "${sources[@]}" --select D,E,F,I,UP --ignore E501
  run_check magic-values ruff check --config "$config/ruff-magic-values.toml" "${sources[@]}" --select PLR2004
fi
if (( result )); then
  echo "PYTHON_QUALITY_CHECKS=fail"
else
  echo "PYTHON_QUALITY_CHECKS=pass"
fi
exit "$result"
