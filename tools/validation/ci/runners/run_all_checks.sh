#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Runs all checks CI automation.
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_paths.rs validates explicit control/runtime paths
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_boundary.rs owns external CI state and exact cleanup
# upstream implementation ../checks/run_python_quality_checks.sh owns Python static quality checks
# upstream implementation ../../../bin/agent-canon invokes the native validation commands
# upstream implementation ../../../runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates structured tool catalog
# upstream implementation ../../../runtime/dispatch/agent-canon/src/responsibility_scope.rs validates responsibility-scope coverage
# upstream implementation ../../../runtime/dispatch/agent-canon/src/codex_agent_role_eval/mod.rs writes the selected role Eval report
# upstream implementation ../../../runtime/dispatch/agent-canon/src/eval_accumulation_check.rs validates eval result accumulation
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_log_archive.rs manages mounted hook/eval log archive branches
# @dependency-end
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"

quality_args=()
skip_docs=0
skip_workflows=0
for option in "$@"; do
  case "$option" in
    --quick) quality_args=(--quick) ;;
    --skip-docs) skip_docs=1 ;;
    --skip-github-workflows) skip_workflows=1 ;;
    *) echo "Unknown option: $option" >&2; exit 1 ;;
  esac
done

prepare_ci_runtime AGENT_CANON_RUN_ALL_CHECKS
AGENT_CANON_CACHE_ROOT="$(runtime_boundary_path "${AGENT_CANON_CACHE_ROOT:-$AGENT_CANON_RUNTIME_ROOT/cache}")"
CARGO_HOME="$(runtime_boundary_path "${CARGO_HOME:-$AGENT_CANON_CACHE_ROOT/cargo-home}")"
AGENT_CANON_CLI_TARGET_DIR="$(runtime_boundary_path "${AGENT_CANON_CLI_TARGET_DIR:-$AGENT_CANON_CACHE_ROOT/cargo-target}")"
CARGO_TARGET_DIR="$(runtime_boundary_path "${CARGO_TARGET_DIR:-$AGENT_CANON_CLI_TARGET_DIR}")"
export AGENT_CANON_CACHE_ROOT CARGO_HOME AGENT_CANON_CLI_TARGET_DIR CARGO_TARGET_DIR
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR"

export GIT_AUTHOR_NAME="${GIT_AUTHOR_NAME:-AgentCanon CI}"
export GIT_AUTHOR_EMAIL="${GIT_AUTHOR_EMAIL:-agent-canon-ci@example.invalid}"
export GIT_COMMITTER_NAME="${GIT_COMMITTER_NAME:-AgentCanon CI}"
export GIT_COMMITTER_EMAIL="${GIT_COMMITTER_EMAIL:-agent-canon-ci@example.invalid}"

checks="${AGENT_CANON_CLI_CMD:-$WORKSPACE_ROOT/tools/bin/agent-canon}"
if [[ -z ${AGENT_CANON_CLI_CMD:-} && ! -x $checks ]]; then
  for binary in "$AGENT_CANON_CLI_TARGET_DIR"/{release,debug}/agent-canon; do
    if [[ -x $binary && -f $binary ]]; then checks=$binary; break; fi
  done
fi
if [[ -x $checks ]]; then
  echo "AGENT_CANON_CLI_MODE=binary"
  echo "AGENT_CANON_CLI_PATH=$checks"
else
  echo "AGENT_CANON_CLI_MODE=missing"
  echo "AGENT_CANON_CLI_BLOCKER=agent_canon_cli_unavailable" >&2
fi

export AGENT_CANON_HOOK_ARCHIVE_DIR="${AGENT_CANON_HOOK_ARCHIVE_DIR:-archive/agent-canon-log}"
archive="$(runtime_boundary_path "$AGENT_CANON_HOOK_ARCHIVE_DIR")"
eval_dir="$(runtime_boundary_path "${AGENT_CANON_CI_EVAL_LOG_DIR:-eval}")"
mkdir -p "$archive" "$eval_dir"
logs="$(mktemp -d "$eval_dir/role-eval.XXXXXX")"
if [[ -z "${AGENT_CANON_CI_EVAL_LOG_DIR:-}" ]]; then
  trap 'rm -rf -- "$logs"' EXIT
fi

eval_args=(--root "$WORKSPACE_ROOT" --runtime-root "$AGENT_CANON_RUNTIME_ROOT")
run_check tool-catalog "$checks" tool-catalog
run_check responsibility-scope "$checks" responsibility-scope --root "$WORKSPACE_ROOT"
role_status=0
(
  umask 077
  "$checks" evaluate-codex-agent-roles "${eval_args[@]}" --run-id run-all-checks --accumulate \
    >"$logs/01-codex-agent-role.stdout.txt" 2>"$logs/01-codex-agent-role.stderr.txt"
) || role_status=$?
record_status role-eval "$role_status"
printf 'Codex role Eval logs: %s\n' "$logs"
run_check eval-accumulation-check "$checks" eval-accumulation-check "${eval_args[@]}"
echo "RUST_CHECKS=owned_by_native_release"
if (( skip_workflows )); then
  echo "GITHUB_WORKFLOW_CHECKS=skip reason=already_checked_by_parent_gate"
else
  run_check workflows check_workflows
fi
if (( skip_docs )); then
  echo "DOCS_CHECKS=skip reason=already_checked_by_parent_gate"
else
  run_check markdown check_markdown
fi
run_check python bash tools/validation/ci/checks/run_python_quality_checks.sh "${quality_args[@]}"
exit "$result"
