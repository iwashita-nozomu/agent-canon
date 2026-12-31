#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Runs header checks and derives the requested reports from one source graph.
# upstream design ../../../documents/design/source-owned-dependency-validation.md source-owned review authority and explicit graph boundary
# upstream design ../../../documents/design/dependency-manifest-design.md dependency manifest DSL and review projections
# upstream design ../../../agents/canonical/CODEX_WORKFLOW.md closeout requires dependency evidence
# upstream implementation ./review_runtime.sh shares the external path boundary
# upstream implementation ./scan_dependency_headers.sh scans repo-wide manifest coverage
# upstream implementation ../../validation/semantic/dependencies/check_dependency_header_format.sh validates repo-wide manifest syntax
# upstream implementation ./check_dependency_graph.sh validates source-derived dependency relations
# downstream implementation ../../runtime/dispatch/agent-canon/tests/support/dependency_checks.rs verifies wrapper behavior
# @dependency-end
set -euo pipefail

ROOT_DIR="$(git -C "$PWD" rev-parse --show-toplevel 2>/dev/null || pwd)"
script_dir="$(dirname "$(realpath "${BASH_SOURCE[0]}")")"
# shellcheck source=review_runtime.sh
source "$script_dir/review_runtime.sh"

CHECK_BIDIRECTIONAL=0
CYCLE_REPORT_ONLY=0
FAIL_MISSING=0
EXPLAIN_MISSING=0
LIST_CHANGED_DEPENDENCIES=0
REPORT_DIR="${AGENT_RUN_REPORT_DIR:-}"
GRAPH_TSV_OUTPUT=""
SEARCH_HITS_FILE=""

usage() {
  cat <<'EOF'
Usage:
  run_repo_dependency_review.sh [--root DIR] [--check-bidirectional] [--cycle-report-only] [--fail-missing] [--allow-frontmatter] [--explain-missing] [--list-changed-dependencies] [--report-dir DIR] [--graph-tsv PATH] [--search-hits-file PATH]

Runs dependency manifest review against all tracked, checkable text files in the repo.
This is intended for checkpoint and final review, not just changed-file closeout.
Missing manifests are report-only by default. `--fail-missing` applies only to an
explicitly selected review.
With --list-changed-dependencies, the source graph checker also prints every dependency
edge declared by, or pointing at, each changed file.
When --report-dir is set, a stable dependency_graph.tsv artifact is generated
directly from dependency headers. With --search-hits-file, text-search hit paths are
expanded into dependency edit-scope candidates and saved beside the graph when
--report-dir is set. Without --search-hits-file, the report directory still
receives changed-file dependency edit-scope evidence.
With --cycle-report-only, dependency cycles stay visible but do not block the
wrapper. Use this only with a durable source-derived graph report artifact.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --root)
      ROOT_DIR="$2"
      shift 2
      ;;
    --check-bidirectional)
      CHECK_BIDIRECTIONAL=1
      shift
      ;;
    --cycle-report-only)
      CYCLE_REPORT_ONLY=1
      shift
      ;;
    --fail-missing)
      FAIL_MISSING=1
      shift
      ;;
    --allow-frontmatter)
      shift
      ;;
    --explain-missing)
      EXPLAIN_MISSING=1
      shift
      ;;
    --list-changed-dependencies)
      LIST_CHANGED_DEPENDENCIES=1
      shift
      ;;
    --report-dir)
      REPORT_DIR="$2"
      shift 2
      ;;
    --graph-tsv)
      GRAPH_TSV_OUTPUT="$2"
      shift 2
      ;;
    --search-hits-file)
      SEARCH_HITS_FILE="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

ROOT_DIR="$(realpath -e "$ROOT_DIR")" || {
  echo "REPO_DEPENDENCY_REVIEW=fail reason=root_missing"
  exit 2
}
require_runtime_boundary REPO_DEPENDENCY_REVIEW || exit $?
export AGENT_CANON_RUNTIME_ROOT="$RUNTIME_ROOT"
export AGENT_CANON_CONTROL_PARENT_ROOT="$CONTROL_ROOT"
if [[ -n "$REPORT_DIR" ]]; then
  REPORT_DIR="$(runtime_path "$REPORT_DIR")" || exit $?
  mkdir -p "$REPORT_DIR"
fi
cd "$ROOT_DIR"

SCAN_DEPENDENCY_HEADERS="${script_dir}/scan_dependency_headers.sh"
CHECK_DEPENDENCY_HEADER_FORMAT="${script_dir}/../../validation/semantic/dependencies/check_dependency_header_format.sh"
CHECK_DEPENDENCY_GRAPH="${script_dir}/check_dependency_graph.sh"
mapfile -t checkable_paths < <(
  git ls-files | awk '
    /^reports\/agents\// { next }
    /^reports\/dependency-review\// { next }
    /\.(bash|cfg|css|h|hpp|html|c|cc|cpp|json|md|py|rst|sh|toml|txt|yaml|yml|zsh)$/ { print }
  '
)

echo "REPO_DEPENDENCY_REVIEW_PATHS=${#checkable_paths[@]}"

scan_args=("$SCAN_DEPENDENCY_HEADERS")
format_args=("$CHECK_DEPENDENCY_HEADER_FORMAT")
if [[ "$FAIL_MISSING" -eq 1 ]]; then
  scan_args+=(--fail-missing)
  format_args+=(--require-header)
fi
if [[ "$EXPLAIN_MISSING" -eq 1 ]]; then
  scan_args+=(--explain-missing)
fi

bash "${scan_args[@]}" "${checkable_paths[@]}"
bash "${format_args[@]}" "${checkable_paths[@]}"

# All views must come from the same set of tracked files and edges.
graph_args=("$CHECK_DEPENDENCY_GRAPH" --root "$ROOT_DIR")
(( CHECK_BIDIRECTIONAL )) && graph_args+=(--check-bidirectional)
(( CYCLE_REPORT_ONLY )) && graph_args+=(--cycle-report-only)
(( LIST_CHANGED_DEPENDENCIES )) && graph_args+=(--list-related --focus-changed)
if [[ -n "$GRAPH_TSV_OUTPUT" ]]; then
  GRAPH_TSV_OUTPUT="$(runtime_path "$GRAPH_TSV_OUTPUT")"
elif [[ -n "$REPORT_DIR" ]]; then
  GRAPH_TSV_OUTPUT="$REPORT_DIR/dependency_graph.tsv"
fi
[[ -z "$GRAPH_TSV_OUTPUT" ]] || graph_args+=(--graph-tsv "$GRAPH_TSV_OUTPUT")
if [[ -n "$SEARCH_HITS_FILE" ]]; then
  graph_args+=(--search-hits-file "$SEARCH_HITS_FILE")
elif [[ -n "$REPORT_DIR" ]]; then
  graph_args+=(--edit-scope-changed)
fi

if [[ -n "$REPORT_DIR" ]]; then
  scope="$(mktemp "$REPORT_DIR/.edit-scope.XXXXXX")"
  trap 'rm -- "$scope"' EXIT
  bash "${graph_args[@]}" "${checkable_paths[@]}" |
    SCOPE_REPORT="$scope" awk '{print} !/^DEPENDENCY_GRAPH_TSV=/ && !/^DEPENDENCY_RELATED_/ {print > ENVIRON["SCOPE_REPORT"]}'
  write_runtime_file "$REPORT_DIR/dependency_edit_scope.txt" "$scope"
else
  bash "${graph_args[@]}" "${checkable_paths[@]}"
fi

echo "REPO_DEPENDENCY_REVIEW=pass"
