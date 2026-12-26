#!/usr/bin/env bash
# @dependency-start
# contract implementation
# responsibility Selects the installed CLI and confines dependency review output to the external runtime.
# upstream implementation ../../runtime/dispatch/agent-canon/src/runtime_paths.rs controls paths and atomic writes
# downstream implementation check_dependency_graph.sh writes the graph
# downstream implementation run_repo_dependency_review.sh writes the edit scope
# @dependency-end

CANON_SOURCE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd -P)"
NATIVE_CLI="${AGENT_CANON_NATIVE_BIN:-${AGENT_CANON_CLI:-$CANON_SOURCE_ROOT/tools/bin/agent-canon}}"
RUNTIME_ROOT="${AGENT_CANON_RUNTIME_ROOT:-}"
CONTROL_ROOT="${AGENT_CANON_CONTROL_PARENT_ROOT:-}"

runtime_path() {
  local candidate="$1"
  local resolved
  if ! resolved="$("$NATIVE_CLI" \
    runtime-paths path --source-root "$CANON_SOURCE_ROOT" --target-root "$ROOT_DIR" \
    --control-parent-root "$CONTROL_ROOT" --runtime-root "$RUNTIME_ROOT" --candidate "$candidate" 2>&1)"; then
    printf 'runtime boundary invalid: %s\n' "$resolved" >&2
    return 2
  fi
  printf '%s\n' "$resolved"
}

write_runtime_file() {
  local candidate="$1"
  local source_file="$2"
  local diagnostic
  if ! diagnostic="$("$NATIVE_CLI" \
    runtime-paths write-file --source-root "$CANON_SOURCE_ROOT" --runtime-root "$RUNTIME_ROOT" \
    --candidate "$candidate" --input "$source_file" 2>&1)"; then
    printf 'runtime boundary invalid: %s\n' "$diagnostic" >&2
    return 2
  fi
}

require_runtime_boundary() {
  local reason
  if [[ -z "$RUNTIME_ROOT" ]]; then reason=runtime_root_required
  elif [[ -z "$CONTROL_ROOT" ]]; then reason=control_root_required
  elif [[ ! -d "$CONTROL_ROOT" ]]; then reason=control_root_missing
  else
    runtime_path .runtime-boundary-probe >/dev/null
    return
  fi
  echo "$1=fail reason=$reason" >&2
  return 2
}
