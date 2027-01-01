#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Runs verifier pre-review checks through the shared Python quality runner.
# upstream design ../../../README.md shared automation index
# upstream implementation ../checks/run_python_quality_checks.sh shared Python quality gate
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_boundary.rs owns external report paths and exact cleanup
# @dependency-end
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

if [[ -z ${AGENT_CANON_RUNTIME_ROOT:-} ]]; then
  parent="$("$cli" runtime-paths root --source-root "$WORKSPACE_ROOT" \
    --runtime-root "${RUNNER_TEMP:-${TMPDIR:-/tmp}}" --create false)"
  scratch="$(mktemp -d "$parent/agent-canon-pre-review.XXXXXXXX")"
  trap 'rm -rf -- "$scratch"' EXIT
  AGENT_CANON_RUNTIME_ROOT="$scratch"
fi
AGENT_CANON_RUNTIME_ROOT="$(runtime_boundary_root "$AGENT_CANON_RUNTIME_ROOT")"
export AGENT_CANON_RUNTIME_ROOT
export AGENT_CANON_CONTROL_PARENT_ROOT="${AGENT_CANON_CONTROL_PARENT_ROOT:-${WORKSPACE_ROOT}}"
TMPDIR="$(runtime_boundary_path "$AGENT_CANON_RUNTIME_ROOT/tmp")"
export TMPDIR
mkdir -p "${TMPDIR}"

runner=tools/validation/ci/checks/run_python_quality_checks.sh
report=""
if [[ -n "${AGENT_REPORT_DIR:-}" ]]; then
  report="$(runtime_boundary_path "$AGENT_REPORT_DIR/verification.txt")"
  mkdir -p "$(dirname "$report")"
  {
    printf 'pre_review_started_at_utc=%s\n' "$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
    printf 'workspace_root=%s\npython_quality_runner=%s\n' "$WORKSPACE_ROOT" "$runner"
  } >"$report"
fi

result=passed
if bash "$runner" "$@"; then
  quality=pass
else
  quality=fail
  result=failed
fi
if [[ -n $report ]]; then
  printf 'python_quality=%s\nstatus=%s\npre_review_finished_at_utc=%s\n' \
    "$quality" "$result" "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" >> "$report"
fi
[[ $result == passed ]] || exit 1
echo "PRE_REVIEW=pass"
