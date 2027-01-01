#!/usr/bin/env bash
# @dependency-start
# contract implementation
# responsibility Shares the repository and runtime boundary between validation commands.
# upstream implementation ../../runtime/dispatch/agent-canon/src/runtime_paths.rs validates paths before writes
# downstream implementation checks/check_agent_canon_pr.sh runs PR checks
# downstream implementation runners/run_all_checks.sh runs selected checks
# @dependency-end

# Resolve from the script so a caller's working directory cannot select another repository.
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd -P)"
cd "$WORKSPACE_ROOT" || exit 2
cli="${AGENT_CANON_NATIVE_BIN:-${AGENT_CANON_CLI:-$WORKSPACE_ROOT/tools/bin/agent-canon}}"

runtime_boundary_root() {
  "$cli" runtime-paths root --source-root "$WORKSPACE_ROOT" --runtime-root "$1"
}

runtime_boundary_path() {
  "$cli" runtime-paths path --source-root "$WORKSPACE_ROOT" \
    --runtime-root "$AGENT_CANON_RUNTIME_ROOT" --candidate "$1"
}

prepare_ci_runtime() {
  local reason
  if [[ -z "${AGENT_CANON_CONTROL_PARENT_ROOT:-}" ]]; then
    reason=control_parent_root_required
  elif [[ -z "${AGENT_CANON_RUNTIME_ROOT:-}" ]]; then
    reason=runtime_root_required
  elif ! "$cli" runtime-paths check-control --source-root "$WORKSPACE_ROOT" \
    --control-parent-root "$AGENT_CANON_CONTROL_PARENT_ROOT"; then
    reason=control_parent_root_is_source
  else
    export AGENT_CANON_PARENT_ROOT="$AGENT_CANON_CONTROL_PARENT_ROOT"
    export AGENT_CANON_ACTIVE_REPOSITORY_ROOT="$AGENT_CANON_CONTROL_PARENT_ROOT"
    unset AGENT_CANON_CHILD_HANDOFF AGENT_CANON_HANDOFF_AUDIENCE AGENT_CANON_CHILD_PURPOSE
    AGENT_CANON_RUNTIME_ROOT="$(runtime_boundary_root "$AGENT_CANON_RUNTIME_ROOT")"
    export AGENT_CANON_RUNTIME_ROOT
    TMPDIR="$(runtime_boundary_path "${TMPDIR:-$AGENT_CANON_RUNTIME_ROOT/tmp}")"
    export TMPDIR
    mkdir -p "$TMPDIR"
    return
  fi
  echo "$1=fail reason=$reason" >&2
  return 2
}

check_workflows() {
  local files=(.github/workflows/*.y*ml) checker status=0 lint_status
  [[ -f "${files[0]}" ]] || return 0
  checker="$(command -v shellcheck)" || return 127
  actionlint -no-color -config-file tools/validation/ci/config/actionlint.yaml \
    -shellcheck "$checker" "${files[@]}" || status=$?
  zizmor --strict-collection --format=plain --color=never --no-progress "${files[@]}" \
    || { lint_status=$?; if (( status == 0 )); then status=$lint_status; fi; }
  return "$status"
}

check_markdown() {
  git ls-files -z -- '*.md' | xargs -0 -r markdownlint-cli2
}

# Preserve each command's exit status and keep running independent checks.
result=0
record_status() {
  printf '%s exit=%d\n' "$1" "$2"
  if (( result == 0 && $2 != 0 )); then result=1; fi
}

run_check() {
  local name=$1 status=0
  shift
  "$@" || status=$?
  record_status "$name" "$status"
}
