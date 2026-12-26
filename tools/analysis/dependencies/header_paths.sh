#!/usr/bin/env bash
# @dependency-start
# contract implementation
# responsibility Shares file selection and the contract registry between the header scanner and formatter.
# upstream design ../../../documents/design/dependency-contract-kinds.toml header surfaces and kinds
# downstream implementation scan_dependency_headers.sh reports absent headers
# downstream implementation ../../validation/semantic/dependencies/check_dependency_header_format.sh checks header syntax
# @dependency-end

# The caller resolves this file before changing to the selected repository.
header_source_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd -P)"
: "${DEPENDENCY_HEADER_SCAN_LINES:=80}"

load_header_paths() {
  cd "$ROOT_DIR" || return 1
  ROOT_DIR="$(pwd -P)"
  local registry="documents/design/dependency-contract-kinds.toml"
  CONTRACT_KIND_REGISTRY_PATH="${DEPENDENCY_CONTRACT_KIND_REGISTRY:-$ROOT_DIR/$registry}"
  if [[ -z "${DEPENDENCY_CONTRACT_KIND_REGISTRY:-}" && ! -f "$CONTRACT_KIND_REGISTRY_PATH" ]]; then
    CONTRACT_KIND_REGISTRY_PATH="$header_source_root/$registry"
  fi
  mapfile -t DECLARED_SURFACES < <(load_declared_surfaces "$CONTRACT_KIND_REGISTRY_PATH")
}

load_declared_surfaces() {
  local registry="$1"
  [[ -f "$registry" ]] || return 0
  awk '
    /^header_surfaces[[:space:]]*=[[:space:]]*\[/ { in_block = 1; next }
    in_block && /^[[:space:]]*\]/ { exit }
    in_block {
      line = $0
      while (match(line, /"[^"]+"/)) {
        print substr(line, RSTART + 1, RLENGTH - 2)
        line = substr(line, RSTART + RLENGTH)
      }
    }
  ' "$registry"
}
matches_declared_surface() {
  local path="$1"
  local pattern=""
  for pattern in "${DECLARED_SURFACES[@]}"; do
    case "$pattern" in
      "$path") return 0 ;;
      */**)
        local prefix="${pattern%/**}"
        [[ "$path" == "$prefix"/* ]] && return 0
        ;;
      *)
        # Registry patterns may include wildcards.
        # shellcheck disable=SC2053
        [[ "$path" == $pattern ]] && return 0
        ;;
    esac
  done
  return 1
}

is_checkable_suffix() {
  case "$1" in
    *.bash|*.cfg|*.css|*.h|*.hpp|*.html|*.c|*.cc|*.cpp|*.md|*.py|*.rst|*.sh|*.toml|*.txt|*.yaml|*.yml|*.zsh)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

is_skip_path() {
  case "$1" in
    .git/*|.pytest_cache/*|.ruff_cache/*|reports/*|LICENSE|LICENSE.*|NOTICE|NOTICE.*|COPYING|COPYING.*)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

is_non_owning_package_marker() {
  local path="$1"
  [[ "${path##*/}" == "__init__.py" ]] || return 1
  local content
  content="$(sed '/^[[:space:]]*$/d' "$path")"
  [[ -z "$content" || "$content" == '"""Repository-local package namespace."""' ]]
}

display_path() {
  local raw="$1"
  raw="${raw#./}"
  if [[ "$raw" = /* ]]; then
    case "$raw" in
      "$ROOT_DIR"/*) printf '%s\n' "${raw#"$ROOT_DIR"/}" ;;
      *) realpath -m --relative-to="$ROOT_DIR" "$raw" ;;
    esac
    return
  fi
  printf '%s\n' "$raw"
}

collect_paths() {
  if [[ ${#INPUT_PATHS[@]} -gt 0 ]]; then
    printf '%s\n' "${INPUT_PATHS[@]}"
    return
  fi
  if [[ "$CHANGED" -eq 1 ]]; then
    {
      git diff --name-only --diff-filter=ACMRT HEAD -- 2>/dev/null || true
      git ls-files --others --exclude-standard 2>/dev/null || true
    } | awk 'NF'
    return
  fi
  git ls-files
}
