#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Validates dependency manifest syntax, contract kind metadata, and responsibility metadata.
# upstream design ../../../../documents/design/source-owned-dependency-validation.md source parser authority
# upstream design ../../../../documents/design/dependency-manifest-design.md dependency manifest DSL design
# upstream implementation ../../../analysis/dependencies/header_paths.sh shared header surface and registry selection
# upstream design ../../../../documents/design/dependency-contract-kinds.toml registered dependency header contract kinds
# upstream implementation ../../../analysis/dependencies/scan_dependency_headers.sh finds files with manifests
# downstream implementation ../../../analysis/dependencies/check_dependency_graph.sh consumes validated manifest lines
# @dependency-end
set -euo pipefail

# shellcheck source=../../../analysis/dependencies/header_paths.sh
source "$(dirname "$(realpath "${BASH_SOURCE[0]}")")/../../../analysis/dependencies/header_paths.sh"
ROOT_DIR="$(git -C "$PWD" rev-parse --show-toplevel 2>/dev/null || pwd)"
REQUIRE_HEADER=0
CHANGED=0
declare -a INPUT_PATHS=()

usage() {
  cat <<'EOF'
Usage:
  check_dependency_header_format.sh [--root DIR] [--changed] [--require-header] [--allow-frontmatter] [paths...]

Validates @dependency-start / @dependency-end manifest syntax.
Files without a manifest are skipped unless --require-header is set.
Each manifest must include one registered `contract <kind>` line.
--allow-frontmatter is accepted for policy-explicit callers; frontmatter is allowed by default.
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
    --require-header)
      REQUIRE_HEADER=1
      shift
      ;;
    --allow-frontmatter)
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

load_contract_kinds() {
  local registry="$1"
  [[ -f "$registry" ]] || return 1
  awk '
    /^[[:space:]]*allowed_kinds[[:space:]]*=/ { in_allowed = 1; next }
    in_allowed && /^[[:space:]]*\]/ { exit }
    in_allowed {
      line = $0
      while (match(line, /"[a-z0-9][a-z0-9-]*"/)) {
        value = substr(line, RSTART + 1, RLENGTH - 2)
        print value
        line = substr(line, RSTART + RLENGTH)
      }
    }
  ' "$registry"
}

mapfile -t ALLOWED_CONTRACT_KINDS < <(load_contract_kinds "$CONTRACT_KIND_REGISTRY_PATH" || true)

contract_kind_allowed() {
  local candidate="$1"
  local allowed
  for allowed in "${ALLOWED_CONTRACT_KINDS[@]}"; do
    [[ "$candidate" == "$allowed" ]] && return 0
  done
  return 1
}

is_historical_issue_path() {
  case "$1" in
    issues/*)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

strip_manifest_line() {
  local line="$1"
  line="${line%$'\r'}"
  line="${line#"${line%%[![:space:]]*}"}"
  case "$line" in
    "# "*) line="${line#\# }" ;;
    "#"*) line="${line#\#}" ;;
  esac
  case "$line" in
    "// "*) line="${line#// }" ;;
    "//"*) line="${line#//}" ;;
  esac
  case "$line" in
    "* "*) line="${line#\* }" ;;
    "*"*) line="${line#\*}" ;;
  esac
  line="${line#"${line%%[![:space:]]*}"}"
  line="${line%"${line##*[![:space:]]}"}"
  line="${line%,}"
  line="${line#"${line%%[![:space:]]*}"}"
  line="${line%"${line##*[![:space:]]}"}"
  if [[ "$line" == \"*\" ]]; then
    line="${line#\"}"
    line="${line%\"}"
  fi
  printf '%s\n' "$line"
}

normalize_path() {
  local source_file="$1"
  local rel_path="$2"
  local source_dir
  local direct_target
  source_dir="$(dirname "$source_file")"
  direct_target="$(realpath -m --relative-to="$ROOT_DIR" "$source_dir/$rel_path")"
  if [[ "$direct_target" == ".." || "$direct_target" == ../* ]]; then
    return 1
  fi
  if [[ "$direct_target" == .codex/personal/skills/*/SKILL.md ]]; then
    "${AGENT_CANON_CLI:-$header_source_root/tools/bin/agent-canon}" source-dependency-graph resolve-targets \
      --root "$ROOT_DIR" --source "$source_file" --target "$rel_path"
  else
    printf "%s\n" "$direct_target"
  fi
}

check_file() {
  local file="$1"
  local -a header=()
  local start_line=0 complete=0 line_no=0 line stripped
  local direction kind rel_path reason target normalized_targets
  local contract_count=0 contract_kind contract_extra
  local coverage_id coverage_requires coverage_terms
  local responsibility_count=0 responsibility_text
  [[ -f "$file" && ! -L "$file" ]] || return 0
  if (( ${#INPUT_PATHS[@]} == 0 )) && ! matches_declared_surface "$file"; then
    return 0
  fi

  # Keep the bounded header so delimiter errors take precedence over field errors.
  while (( line_no < DEPENDENCY_HEADER_SCAN_LINES )) && { IFS= read -r line || [[ -n "$line" ]]; }; do
    line_no=$((line_no + 1))
    stripped="$(strip_manifest_line "$line")"
    case "$stripped" in
      @dependency-start)
        if (( start_line )); then
          echo "$file: duplicate @dependency-start before @dependency-end"
          return 1
        fi
        start_line=$line_no ;;
      @dependency-end)
        if (( !start_line )); then
          echo "$file: @dependency-end appears before @dependency-start"
          return 1
        fi
        complete=1
        break ;;
      *) if (( start_line )); then header+=("$stripped"); fi ;;
    esac
  done < "$file"
  if (( !start_line )); then
    if (( REQUIRE_HEADER )) && is_checkable_suffix "$file"; then
      echo "$file: missing dependency manifest markers"
      return 1
    fi
    return 0
  fi
  if (( !complete )); then
    echo "$file: expected one top dependency manifest block"
    return 1
  fi

  line_no=$start_line
  for stripped in "${header[@]}"; do
    line_no=$((line_no + 1))
    case "$stripped" in
      ""|"/*"|"*/"|"<!--"|"-->"|'"""'|"'''" )
        continue
        ;;
    esac
    if [[ "$stripped" == responsibility[[:space:]]* ]]; then
      responsibility_text="${stripped#responsibility}"
      responsibility_text="${responsibility_text#"${responsibility_text%%[![:space:]]*}"}"
      if [[ -z "$responsibility_text" ]]; then
        echo "$file:$line_no: responsibility line must include a role statement"
        return 1
      fi
      responsibility_count=$((responsibility_count + 1))
      continue
    fi
    if [[ "$stripped" == contract[[:space:]]* ]]; then
      read -r _ contract_kind contract_extra <<< "$stripped"
      if [[ -z "${contract_kind:-}" || -n "${contract_extra:-}" ]]; then
        echo "$file:$line_no: contract line must be: contract <registered-kind>; fix: choose one allowed_kinds entry from $CONTRACT_KIND_REGISTRY_PATH"
        return 1
      fi
      if [[ ! "$contract_kind" =~ ^[a-z0-9][a-z0-9-]*$ ]]; then
        echo "$file:$line_no: invalid contract kind token '$contract_kind'; fix: use lowercase kebab-case from $CONTRACT_KIND_REGISTRY_PATH"
        return 1
      fi
      if ! contract_kind_allowed "$contract_kind"; then
        echo "$file:$line_no: unregistered contract kind '$contract_kind'; fix: use an existing allowed_kinds entry from $CONTRACT_KIND_REGISTRY_PATH or update the registry with review"
        return 1
      fi
      contract_count=$((contract_count + 1))
      continue
    fi
    if [[ "$stripped" == coverage[[:space:]]* ]]; then
      read -r _ coverage_id coverage_requires coverage_terms <<< "$stripped"
      if [[ -z "${coverage_id:-}" || -z "${coverage_requires:-}" || -z "${coverage_terms:-}" ]]; then
        echo "$file:$line_no: coverage line must be: coverage id requires term group"
        return 1
      fi
      if [[ "$coverage_requires" != "requires" ]]; then
        echo "$file:$line_no: coverage line must use 'requires'"
        return 1
      fi
      continue
    fi
    read -r direction kind rel_path reason <<< "$stripped"
    if [[ -z "${direction:-}" || -z "${kind:-}" || -z "${rel_path:-}" || -z "${reason:-}" ]]; then
      echo "$file:$line_no: dependency line must be: direction kind relative-path reason"
      return 1
    fi
    if [[ "$direction" != "upstream" && "$direction" != "downstream" ]]; then
      echo "$file:$line_no: invalid direction '$direction'"
      return 1
    fi
    if [[ "$kind" != "design" && "$kind" != "implementation" &&
      "$kind" != "environment" && "$kind" != "reference" ]]; then
      echo "$file:$line_no: invalid kind '$kind'"
      return 1
    fi
    if [[ "$rel_path" = /* || "$rel_path" == *"://"* ]]; then
      echo "$file:$line_no: dependency path must be relative: $rel_path"
      return 1
    fi
    if ! normalized_targets="$(normalize_path "$file" "$rel_path")"; then
      echo "$file:$line_no: dependency target escapes repository root: $rel_path"
      return 1
    fi
    while IFS= read -r target; do
      [[ -n "$target" ]] || continue
      if [[ ! -e "$target" ]]; then
        # Issue files are durable mirrors. Their dependency paths describe the
        # historical repository state and must not be rewritten as part of a
        # current document relocation.
        if is_historical_issue_path "$file"; then
          continue
        fi
        echo "$file:$line_no: dependency target does not exist: $rel_path"
        return 1
      fi
    done <<< "$normalized_targets"
  done

  if [[ "$responsibility_count" -ne 1 ]]; then
    echo "$file: dependency manifest must contain exactly one responsibility line"
    return 1
  fi
  if [[ "$contract_count" -gt 1 ]]; then
    echo "$file: dependency manifest must contain exactly one contract line; fix: keep one 'contract <registered-kind>' line immediately after @dependency-start"
    return 1
  fi
  if [[ "$contract_count" -ne 1 ]]; then
    echo "$file: dependency manifest must contain exactly one contract line; fix: add 'contract <registered-kind>' after @dependency-start and choose the kind from $CONTRACT_KIND_REGISTRY_PATH"
    return 1
  fi
}

if [[ "${#ALLOWED_CONTRACT_KINDS[@]}" -eq 0 ]]; then
  echo "missing dependency contract kind registry: $CONTRACT_KIND_REGISTRY_PATH; fix: restore documents/design/dependency-contract-kinds.toml or set DEPENDENCY_CONTRACT_KIND_REGISTRY to the canonical registry"
  echo "DEPENDENCY_HEADER_FORMAT=fail"
  exit 1
fi

failures=0
while IFS= read -r raw_path; do
  [[ -n "$raw_path" ]] || continue
  path="${raw_path#./}"
  if [[ "$path" = /* ]]; then
    path="$(realpath -m --relative-to="$ROOT_DIR" "$path")"
  fi
  is_skip_path "$path" && continue
  is_non_owning_package_marker "$path" && continue
  if ! check_file "$path"; then
    failures=$((failures + 1))
  fi
done < <(collect_paths)

if [[ "$failures" -gt 0 ]]; then
  echo "DEPENDENCY_HEADER_FORMAT=fail"
  exit 1
fi

echo "DEPENDENCY_HEADER_FORMAT=pass"
