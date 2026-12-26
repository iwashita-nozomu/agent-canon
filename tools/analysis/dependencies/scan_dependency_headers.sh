#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Provides scan dependency headers agent workflow automation.
# upstream design ../../../documents/design/source-owned-dependency-validation.md tracked-source authority
# upstream design ../../../documents/design/dependency-manifest-design.md dependency manifest DSL design
# upstream implementation ./header_paths.sh selects tracked inputs and the active registry
# downstream implementation ../../validation/semantic/dependencies/check_dependency_header_format.sh validates manifest syntax
# downstream implementation ./check_dependency_graph.sh consumes manifest edges
# @dependency-end
set -euo pipefail

# shellcheck source=header_paths.sh
source "$(dirname "$(realpath "${BASH_SOURCE[0]}")")/header_paths.sh"
ROOT_DIR="$(git -C "$PWD" rev-parse --show-toplevel 2>/dev/null || pwd)"
FAIL_MISSING=0
CHANGED=0
EXPLAIN_MISSING=0
MISSING_PREVIEW_LINES="${DEPENDENCY_MISSING_PREVIEW_LINES:-20}"
declare -a INPUT_PATHS=()

usage() {
  cat <<'EOF'
Usage:
  scan_dependency_headers.sh [--root DIR] [--changed] [--fail-missing] [--allow-frontmatter] [--explain-missing] [paths...]

Scans checkable text files for @dependency-start / @dependency-end manifest markers.
Without --fail-missing this is report-only and exits 0.
--allow-frontmatter is accepted for policy-explicit callers; frontmatter is allowed by default.
--explain-missing prints a short first-lines preview and owner classification for missing manifests.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --root)
      ROOT_DIR="$2"
      shift 2
      ;;
    --changed)
      CHANGED=1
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
    -h|--help)
      usage
      exit 0
      ;;
    *)
      INPUT_PATHS+=("$1")
      shift
      ;;
  esac
done

load_header_paths

missing_reason() {
  awk -v limit="$DEPENDENCY_HEADER_SCAN_LINES" '
    NR > limit { exit }
    /@dependency-start/ { start=1 }
    /@dependency-end/ { finish=1 }
    start && finish { exit }
    END {
      if (!start && !finish) part="start_and_end_markers"
      else if (!start) part="start_marker"
      else if (!finish) part="end_marker"
      if (part) print "missing_" part "_in_first_" limit "_lines"
    }
  ' "$1"
}

missing=0
checked=0
skipped=0
missing_root_view=0

while IFS= read -r raw_path; do
  [[ -n "$raw_path" ]] || continue
  path="$(display_path "$raw_path")"
  if [[ ! -f "$path" || -L "$path" ]] || is_skip_path "$path" ||
     ! is_checkable_suffix "$path" || is_non_owning_package_marker "$path" ||
     { (( ${#INPUT_PATHS[@]} == 0 )) && ! matches_declared_surface "$path"; } ||
     ! LC_ALL=C grep -Iq . "$path" 2>/dev/null; then
    skipped=$((skipped + 1))
    continue
  fi
  checked=$((checked + 1))
  reason="$(missing_reason "$path")"
  [[ -n "$reason" ]] || continue
  missing=$((missing + 1))
  case "$path" in
    .github/workflows/agent-coordination.yml|.github/PULL_REQUEST_TEMPLATE/agent_canon.md)
      owner=root_view
      missing_root_view=$((missing_root_view + 1))
      ;;
    *) owner=product_file ;;
  esac
  echo "MISSING_DEPENDENCY_MANIFEST=$path owner=$owner realpath=$(realpath -m --relative-to="$ROOT_DIR" "$path") reason=$reason"
  if (( EXPLAIN_MISSING )); then
    echo "MISSING_DEPENDENCY_EXPLANATION_BEGIN=$path"
    echo "MISSING_DEPENDENCY_REASON=$path $reason"
    echo "MISSING_DEPENDENCY_PREVIEW_LINES=$path count=$MISSING_PREVIEW_LINES"
    sed -n "1,${MISSING_PREVIEW_LINES}p" "$path" | nl -ba -w1 -s ':'
    echo "MISSING_DEPENDENCY_EXPLANATION_END=$path"
  fi
done < <(collect_paths)

echo "DEPENDENCY_HEADER_SCAN_CHECKED=$checked"
echo "DEPENDENCY_HEADER_SCAN_SKIPPED=$skipped"
echo "DEPENDENCY_HEADER_SCAN_MISSING=$missing"
echo "DEPENDENCY_HEADER_SCAN_MISSING_BY_OWNER product_file=$((missing - missing_root_view)) root_view=$missing_root_view symlink=0 submodule_source=0 other=0"
echo "DEPENDENCY_HEADER_SCAN_BLOCKING=$missing"

if (( missing && FAIL_MISSING )); then
  echo "DEPENDENCY_HEADER_SCAN=fail"
  exit 1
fi
echo "DEPENDENCY_HEADER_SCAN=pass"
