#!/usr/bin/env bash
# @dependency-start
# contract agent-runtime
# responsibility Owns host distribution and source synchronization.
# upstream design ../../../documents/design/agent-canon-bootstrap-tool-runtime.md host distribution contract
# upstream design ../../../documents/runtime/bootstrap-runtime.md source sync and global Codex config lifecycle
# upstream implementation ../../../.codex/config.toml canonical managed context defaults
# downstream implementation ../../../tests/bootstrap/test_bootstrap_shell.py host lifecycle behavior tests
# @dependency-end

set -euo pipefail

_agent_canon_json_error() {
  local code=$1 detail=$2
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"error","code":"%s","detail":"%s"}\n' \
    "${code//\\/\\\\}" "${detail//\\/\\\\}" >&2
  return 2
}

_agent_canon_json_warning() {
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"warning","code":"%s","detail":"%s"}\n' \
    "$(_agent_canon_json_escape "$1")" "$(_agent_canon_json_escape "$2")" >&2
}

_agent_canon_usage() {
  cat <<'USAGE'
usage: bootstrap.sh --control-parent-root PATH OPERATION [ACTION]

OPERATION: install | update | status | uninstall | sync | scheduler | codex

Sync follows origin/main. Source-free Codex bundles use the packaged host adapter.
Use project commands, native Codex and external tools directly.
USAGE
}

_agent_canon_operation_usage() {
  local operation=$1
  cat <<USAGE
usage: bootstrap.sh $operation [OPTIONS]

AgentCanon $operation operation. Use bootstrap.sh --help for the complete
host adapter command list.
USAGE
}


_agent_canon_json_escape() {
  local value=$1
  value=${value//\\/\\\\}
  value=${value//\"/\\\"}
  value=${value//$'\n'/\\n}
  value=${value//$'\r'/\\r}
  value=${value//$'\t'/\\t}
  printf '%s' "$value"
}

_agent_canon_source_sync_write() {
  local status=$1 code=$2 source_root=$3 source_head=$4 source_tree=$5
  local remote=$6 remote_url=$7 branch=$8 updated_at=$9 failure=${10:-}
  [[ "$status" == success || "$status" == failed ]] || return 64
  [[ "$code" =~ ^[a-z][a-z0-9_]*$ ]] || return 64
  if [[ "$status" == success ]]; then
    [[ -z "$failure" ]] || return 64
  else
    [[ "$failure" =~ ^[a-z][a-z0-9_]*$ ]] || return 64
  fi
  [[ "$source_root" == /* && "$source_root" != *$'\n'* && "$source_root" != *$'\r'* &&
     "$source_root" != *$'\t'* ]] || return 64
  [[ "$source_root" != *'"'* && "$source_root" != *'\'* ]] || return 64
  [[ "$source_head" == unknown || "$source_head" =~ ^[0-9a-f]{40}$ ]] || return 64
  [[ "$source_tree" == unknown || "$source_tree" =~ ^[0-9a-f]{40}$ ]] || return 64
  [[ "$remote" =~ ^[A-Za-z0-9_.-]+$ ]] || return 64
  [[ "$branch" =~ ^[A-Za-z0-9._/-]+$ ]] || return 64
  [[ "$remote_url" == unknown ||
     ( -n "$remote_url" && "$remote_url" != *$'\n'* && "$remote_url" != *$'\r'* &&
       "$remote_url" != *$'\t'* &&
       "$remote_url" != *'"'* && "$remote_url" != *'\'* ) ]] || return 64
  [[ "$updated_at" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] || return 64

  local state_root=$AGENT_CANON_RUNTIME_ROOT/source-sync state_path tmp
  [[ ! -L "$AGENT_CANON_RUNTIME_ROOT" && ! -L "$state_root" &&
     ! -L "$state_root/source-sync.json" ]] || return 65
  mkdir -p -- "$state_root" || return 66
  chmod 755 -- "$state_root" || return 66
  tmp=$(mktemp "$state_root/.source-sync.json.XXXXXX") || return 66
  local escaped_root escaped_remote_url escaped_failure
  escaped_root=$(_agent_canon_json_escape "$source_root")
  escaped_remote_url=$(_agent_canon_json_escape "$remote_url")
  escaped_failure=$(_agent_canon_json_escape "$failure")
  state_path="$state_root/source-sync.json"
  if ! {
    printf '{"schema":"agent-canon.source-sync.v1","status":"%s","code":"%s","source_root":"%s","source_head":"%s","source_tree":"%s","remote":"%s","remote_url":"%s","branch":"%s","updated_at":"%s"' \
      "$status" "$code" "$escaped_root" "$source_head" "$source_tree" "$remote" \
      "$escaped_remote_url" "$branch" "$updated_at"
    if [[ "$status" == failed ]]; then
      printf ',"failure":"%s"' "$escaped_failure"
    fi
    printf '}\n'
  } > "$tmp"; then
    rm -f -- "$tmp"
    return 66
  fi
  if ! chmod 644 -- "$tmp"; then
    rm -f -- "$tmp"
    return 66
  fi
  # Test hooks may stop this transition after the complete temporary record is
  # written.  The destination is deliberately untouched until the rename.
  if [[ "${AGENT_CANON_TEST_INTERRUPT_STATE_WRITE:-0}" == 1 ||
        "${AGENT_CANON_TEST_INTERRUPT_SOURCE_SYNC_WRITE:-0}" == 1 ]]; then
    rm -f -- "$tmp"
    return 99
  fi
  if ! mv -f -- "$tmp" "$state_path"; then
    rm -f -- "$tmp"
    return 66
  fi
  return 0
}

_agent_canon_source_sync_json() {
  local state_path="$AGENT_CANON_RUNTIME_ROOT/source-sync/source-sync.json" state
  if [[ ! -f "$state_path" || -L "$state_path" ]]; then
    printf 'null'
    return 0
  fi
  state=$(<"$state_path") || return 1
  [[ "$state" != *$'\n'* && "$state" != *$'\r'* ]] || return 1
  local record_re='^\{"schema":"agent-canon.source-sync.v1","status":"(success|failed)","code":"([a-z][a-z0-9_]*)","source_root":"([^"]*)","source_head":"(unknown|[0-9a-f]{40})","source_tree":"(unknown|[0-9a-f]{40})","remote":"([A-Za-z0-9_.-]+)","remote_url":"([^"]+)","branch":"([A-Za-z0-9._/-]+)","updated_at":"([0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z)"(,"failure":"([a-z][a-z0-9_]*)")?\}$'
  [[ "$state" =~ $record_re ]] || return 1
  local status=${BASH_REMATCH[1]} source_root=${BASH_REMATCH[3]}
  local source_head=${BASH_REMATCH[4]} source_tree=${BASH_REMATCH[5]}
  local remote=${BASH_REMATCH[6]} remote_url=${BASH_REMATCH[7]}
  local branch=${BASH_REMATCH[8]} updated_at=${BASH_REMATCH[9]}
  local failure=${BASH_REMATCH[11]:-}
  [[ "$source_root" == /* ]] || return 1
  [[ "$source_root" != *'\'* && "$source_root" != *$'\t'* &&
     "$remote_url" != *'\'* && "$remote_url" != *$'\t'* ]] || return 1
  [[ "$status" == success && -z "$failure" ||
     "$status" == failed && -n "$failure" ]] || return 1
  printf '%s' "$state"
}

_agent_canon_ensure_source_sync_state() {
  local state_dir="$AGENT_CANON_RUNTIME_ROOT/source-sync"
  local state_path="$state_dir/source-sync.json"
  mkdir -p -- "$state_dir"
  if [[ -e "$state_path" || -L "$state_path" ]]; then
    [[ -f "$state_path" && ! -L "$state_path" ]] ||
      _agent_canon_json_error source_sync_state_invalid \
        "source-sync state must be a regular file"
    chmod 644 -- "$state_path" ||
      _agent_canon_json_error source_sync_state_invalid \
        "source-sync state permissions could not be restricted"
    return 0
  fi
  local source_head=${AGENT_CANON_SYNC_INITIAL_HEAD:-unknown}
  local source_tree=${AGENT_CANON_SYNC_INITIAL_TREE:-unknown}
  local source_remote=${AGENT_CANON_SYNC_INITIAL_REMOTE:-origin}
  local source_remote_url=${AGENT_CANON_SYNC_INITIAL_REMOTE_URL:-unknown}
  local source_branch=${AGENT_CANON_SYNC_INITIAL_BRANCH:-main}
  if [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]]; then
    source_remote=bundle
    source_remote_url=unknown
    source_branch=bundle
  else
    source_head=$(git -C "$AGENT_CANON_REPOSITORY_ROOT" rev-parse --verify HEAD 2>/dev/null) || :
    source_tree=$(git -C "$AGENT_CANON_REPOSITORY_ROOT" rev-parse --verify 'HEAD^{tree}' 2>/dev/null) || :
  fi
  [[ "$source_head" =~ ^[0-9a-f]{40}$ ]] || source_head=unknown
  [[ "$source_tree" =~ ^[0-9a-f]{40}$ ]] || source_tree=unknown
  _agent_canon_source_sync_write success not_run "$AGENT_CANON_REPOSITORY_ROOT" \
    "$source_head" "$source_tree" "$source_remote" "$source_remote_url" \
    "$source_branch" \
    "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" ||
    _agent_canon_json_error source_sync_state_write_failed \
      "initial source-sync state could not be atomically published"
}

_agent_canon_source_sync_failure() {
  local code=$1 detail=$2 write_rc=0
  if [[ "${AGENT_CANON_SYNC_SKIP_STATE:-0}" != 1 ]]; then
    _agent_canon_source_sync_write failed "$code" \
      "${AGENT_CANON_SYNC_SOURCE_ROOT:-$AGENT_CANON_REPOSITORY_ROOT}" \
      "${AGENT_CANON_SYNC_SOURCE_HEAD:-unknown}" \
      "${AGENT_CANON_SYNC_SOURCE_TREE:-unknown}" \
      "${AGENT_CANON_SYNC_REMOTE:-origin}" \
      "${AGENT_CANON_SYNC_REMOTE_URL:-unknown}" \
      "${AGENT_CANON_SYNC_BRANCH:-main}" \
      "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" "$code" || write_rc=$?
    if ((write_rc != 0)); then
      _agent_canon_json_error source_sync_state_write_failed \
        "source-sync failure state could not be atomically published"
      return 2
    fi
  fi
  _agent_canon_json_error "$code" "$detail"
}

_agent_canon_advance_source() {
  local install_root=$1 source_before
  AGENT_CANON_SYNC_SOURCE_ROOT=$install_root
  AGENT_CANON_SYNC_REMOTE=origin
  AGENT_CANON_SYNC_BRANCH=main
  AGENT_CANON_SYNC_REMOTE_URL=unknown
  AGENT_CANON_SYNC_SOURCE_HEAD=unknown
  AGENT_CANON_SYNC_SOURCE_TREE=unknown
  AGENT_CANON_SYNC_CODE=updated
  source_before=$(git -C "$install_root" rev-parse --verify HEAD 2>/dev/null) || :
  if ! git -C "$install_root" fetch origin main; then
    _agent_canon_source_sync_failure source_remote_unavailable "source-sync fetch failed"
    return 2
  fi
  if ! git -C "$install_root" checkout --force -B main FETCH_HEAD; then
    _agent_canon_source_sync_failure source_remote_unavailable "source-sync checkout failed"
    return 2
  fi
  AGENT_CANON_SYNC_SOURCE_HEAD=$(git -C "$install_root" rev-parse --verify HEAD 2>/dev/null) ||
    AGENT_CANON_SYNC_SOURCE_HEAD=unknown
  AGENT_CANON_SYNC_SOURCE_TREE=$(git -C "$install_root" rev-parse --verify 'HEAD^{tree}' 2>/dev/null) ||
    AGENT_CANON_SYNC_SOURCE_TREE=unknown
  if [[ "$source_before" == "$AGENT_CANON_SYNC_SOURCE_HEAD" ]]; then
    AGENT_CANON_SYNC_CODE=up_to_date
  fi
  _agent_canon_source_sync_write success "$AGENT_CANON_SYNC_CODE" "$install_root" \
    "$AGENT_CANON_SYNC_SOURCE_HEAD" "$AGENT_CANON_SYNC_SOURCE_TREE" origin unknown main \
    "$(date -u '+%Y-%m-%dT%H:%M:%SZ')" || {
      _agent_canon_json_error source_sync_state_write_failed \
        "source-sync state could not be atomically published"
      return 2
    }
}

_agent_canon_host_native_cli() {
  if [[ -n "${AGENT_CANON_NATIVE_BIN:-}" ]]; then
    printf '%s\n' "$AGENT_CANON_NATIVE_BIN"
  elif [[ -n "${AGENT_CANON_CLI:-}" ]]; then
    printf '%s\n' "$AGENT_CANON_CLI"
  elif [[ -x "$HOME/.local/bin/agent-canon" ]]; then
    printf '%s\n' "$HOME/.local/bin/agent-canon"
  else
    printf '%s\n' "$AGENT_CANON_REPOSITORY_ROOT/tools/bin/agent-canon"
  fi
}

_agent_canon_update_native_cli() (
  set -euo pipefail
  local home_root
  home_root=$(CDPATH= cd -- "$HOME" && pwd -P)
  [[ "${AGENT_CANON_CONTROL_ROOT:-}" == "$home_root" ]] || return 0
  [[ -z "${AGENT_CANON_NATIVE_BIN:-${AGENT_CANON_CLI:-}}" ]] || return 0
  local managed_link="$home_root/.local/bin/agent-canon"
  local native_root="$home_root/.local/share/agent-canon/native"
  local current= package target= binary_name=agent-canon verifier=
  if [[ -L "$managed_link" ]]; then
    current=$(readlink "$managed_link")
    case "$current" in
      "$native_root"/v*/agent-canon-*/bin/agent-canon|"$native_root"/v*/agent-canon-*/bin/agent-canon.exe)
        _agent_canon_validate_new_path "${current%/*}" "installed native directory" || exit 2
        [[ -f "$current" && ! -L "$current" && -x "$current" ]] || { _agent_canon_json_error native_update_unavailable "installed native verifier is unavailable"; exit 2; }
        [[ "${1:-}" != install ]] || return 0
        package=${current%/bin/*}
        [[ "${package##*/}" =~ ^agent-canon-[0-9]+\.[0-9]+\.[0-9]+-(.+)$ ]] || return 0
        target=${BASH_REMATCH[1]}
        binary_name=${current##*/}
        verifier=$current
        ;;
      *) [[ "$managed_link" -ef "$AGENT_CANON_REPOSITORY_ROOT/tools/bin/agent-canon" ]] || return 0 ;;
    esac
  elif [[ -e "$managed_link" ]] || command -v agent-canon >/dev/null; then
    return 0
  fi
  if [[ -z "$target" ]]; then
    case "$(uname -s)/$(uname -m)" in
      Linux/x86_64) target=x86_64-unknown-linux-gnu ;;
      Linux/aarch64|Linux/arm64) target=aarch64-unknown-linux-gnu ;;
      Darwin/x86_64) target=x86_64-apple-darwin ;;
      Darwin/arm64) target=aarch64-apple-darwin ;;
      MINGW*/x86_64|MSYS*/x86_64) target=x86_64-pc-windows-msvc; binary_name=agent-canon.exe ;;
      *) _agent_canon_json_error native_platform_unsupported "no native release for this platform"; exit 2 ;;
    esac
  fi
  _agent_canon_validate_new_path "$native_root" "native install root" || exit 2
  _agent_canon_validate_new_path "${managed_link%/*}" "native binary directory" || exit 2
  mkdir -p -- "$native_root" "${managed_link%/*}" || exit 2
  local tag version package_name destination
  tag=$(curl --fail --silent --show-error --location --head \
    --proto '=https' --proto-redir '=https' --output /dev/null \
    --write-out '%{url_effective}' https://github.com/iwashita-nozomu/agent-canon/releases/latest)
  tag=${tag#https://github.com/iwashita-nozomu/agent-canon/releases/tag/}
  [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    _agent_canon_json_error native_release_invalid "latest release did not resolve to a stable version"
    exit 2
  }
  version=${tag#v}
  package_name="agent-canon-${version}-${target}"
  destination="$native_root/$tag/$package_name"
  _agent_canon_validate_new_path "$destination" "native release destination" || exit 2
  if [[ "$current" == "$destination/bin/$binary_name" ]]; then
    printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"native_update","code":"up_to_date","version":"%s"}\n' "$version"
    return 0
  fi
  if ! git -C "$AGENT_CANON_REPOSITORY_ROOT" rev-parse --verify --quiet "refs/tags/$tag^{commit}" >/dev/null; then
    git -C "$AGENT_CANON_REPOSITORY_ROOT" fetch origin tag "$tag" || exit 2
  fi
  local suffix observed_version
  # Subshell-owned paths remain available to Bash 3's EXIT handler.
  native_update_stage= native_update_link_stage=
  trap '[[ -z "$native_update_stage" || ! -d "$native_update_stage" ]] || rm -r -- "$native_update_stage"; [[ -z "$native_update_link_stage" || ! -d "$native_update_link_stage" ]] || rm -r -- "$native_update_link_stage"' EXIT
  native_update_stage=$(mktemp -d "$native_root/.update.XXXXXX") || exit 2
  mkdir "$native_update_stage/assets" "$native_update_stage/unpacked" || exit 2
  for suffix in tar.gz tar.gz.sha256 zip zip.sha256; do
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
      --output "$native_update_stage/assets/$package_name.$suffix" \
      "https://github.com/iwashita-nozomu/agent-canon/releases/download/$tag/$package_name.$suffix" || exit 2
  done
  # Compare checksum output for the known archive names.
  (
    cd "$native_update_stage/assets" || exit 2
    if [[ "$(uname -s)" == Darwin ]]; then
      shasum -a 256 "$package_name.tar.gz" "$package_name.zip"
    else
      sha256sum "$package_name.tar.gz" "$package_name.zip"
    fi | cmp -- - <(cat "$package_name.tar.gz.sha256" "$package_name.zip.sha256")
  ) || exit 2
  local archive="$native_update_stage/assets/$package_name.tar.gz"
  if [[ -z "$verifier" ]]; then
    verifier="$native_update_stage/verifier"
    tar -xOzf "$archive" "$package_name/bin/$binary_name" > "$verifier" || exit 2
    chmod 700 "$verifier" || exit 2
  fi
  "$verifier" template-bundle native-verify \
    --source-root "$AGENT_CANON_REPOSITORY_ROOT" --source-ref "refs/tags/$tag" \
    --root "$native_update_stage/assets" --target "$target" >/dev/null || exit 2
  tar -xzf "$archive" -C "$native_update_stage/unpacked" || exit 2
  local candidate="$native_update_stage/unpacked/$package_name/bin/$binary_name"
  observed_version=$("$candidate" --version) || exit 2
  [[ "$observed_version" == "agent-canon $version" ]] || {
    _agent_canon_json_error native_release_invalid "downloaded executable version differs from its release"
    exit 2
  }
  if [[ -e "$destination" ]]; then
    diff -qr -- "$native_update_stage/unpacked/$package_name" "$destination" || exit 2
  else
    mkdir -p "$native_root/$tag"
    mv -- "$native_update_stage/unpacked/$package_name" "$native_root/$tag/" || exit 2
  fi
  if [[ -z "$current" ]]; then
    ln -sT -- "$destination/bin/$binary_name" "$managed_link"
    exit $?
  fi
  [[ -L "$managed_link" && "$(readlink "$managed_link")" == "$current" ]] || {
    _agent_canon_json_error native_install_changed "active native installation changed during download"
    exit 2
  }
  native_update_link_stage=$(mktemp -d "${managed_link%/*}/.agent-canon-update.XXXXXX") || exit 2
  ln -s "$destination/bin/$binary_name" "$native_update_link_stage/agent-canon" || exit 2
  mv -f -- "$native_update_link_stage/agent-canon" "$managed_link" || exit 2
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"native_update","code":"updated","version":"%s"}\n' "$version"
)

_agent_canon_sync_operation() (
  # The scheduler advances source and drains each existing archive owner in
  # one serialized host run.  A source-update failure does not suppress
  # delivery of already-pending runtime artifacts.
  set +e
  local install_root=${AGENT_CANON_REPOSITORY_ROOT:-}
  local source_rc=0 native_rc=0 archive_rc=0
  local previous_head current_head
  local -x PATH="$PATH:$HOME/.local/bin"
  if [[ -d "$install_root" && ! -L "$install_root" ]]; then
    previous_head=$(git -C "$install_root" rev-parse HEAD 2>/dev/null)
    _agent_canon_advance_source "$install_root" || source_rc=$?
    current_head=$(git -C "$install_root" rev-parse HEAD 2>/dev/null)
  else
    _agent_canon_source_sync_failure install_root_invalid \
      "source-sync install root is not a directory"
    source_rc=2
  fi
  _agent_canon_update_native_cli
  native_rc=$?
  if ((source_rc == 0 && native_rc == 0)); then
    local refresh=0
    [[ "$previous_head" == "$current_head" ]] || refresh=1
    _agent_canon_distribute_host "$refresh" || source_rc=$?
    if [[ "$previous_head" != "$current_head" ]] && ! _agent_canon_scheduler_locked enable; then
      _agent_canon_json_warning systemd_user_unavailable "automatic sync remains manual"
    fi
  fi

  local archive_cli
  archive_cli=$(_agent_canon_host_native_cli)
  if [[ -x "$archive_cli" ]]; then
    local -a remote=()
    if [[ -n "${AGENT_CANON_LOG_REMOTE:-}" ]]; then remote=(--remote "$AGENT_CANON_LOG_REMOTE"); fi
    "$archive_cli" runtime-log-archive-git \
      --canon-root "$install_root" "${remote[@]}" \
      --archive-root "$AGENT_CANON_PRIVATE_LOG_ROOT" \
      --runtime-root "$AGENT_CANON_RUNTIME_ROOT" \
      sync --include-main-evals || archive_rc=$?
  else
    _agent_canon_json_error runtime_archive_unavailable \
      "runtime archive owner is unavailable for scheduled hook delivery"
    archive_rc=2
  fi

  ((source_rc == 0)) || exit "$source_rc"
  ((native_rc == 0)) || exit "$native_rc"
  exit "$archive_rc"
)

_agent_canon_validate_new_path() {
  local path=$1 field=$2 current=/ remaining component
  [[ "$path" == /* ]] ||
    _agent_canon_json_error path_invalid "$field must be absolute"
  remaining=${path#/}
  while [[ -n "$remaining" ]]; do
    if [[ "$remaining" == */* ]]; then
      component=${remaining%%/*}
      remaining=${remaining#*/}
    else
      component=$remaining
      remaining=
    fi
    [[ -n "$component" ]] || continue
    current="$current$component"
    if [[ -L "$current" ]]; then
      _agent_canon_json_error symlink_path_rejected "$field contains a symlink: $current"
      return 2
    fi
    if [[ -e "$current" && ! -d "$current" ]]; then
      _agent_canon_json_error path_not_directory "$field component is not a directory: $current"
      return 2
    fi
    current="$current/"
  done
}

_agent_canon_validate_roots() {
  local control default_runtime
  if ! control=$(CDPATH= cd -- "$AGENT_CANON_CONTROL_ROOT" 2>/dev/null && pwd -P); then
    control=
  fi
  [[ -n "$control" && -d "$control" ]] || {
    _agent_canon_json_error control_root_invalid "control parent root must be an existing directory"
    return 2
  }
  AGENT_CANON_CONTROL_ROOT=$control
  default_runtime="$AGENT_CANON_CONTROL_ROOT/.runtime"
  if [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]]; then
    AGENT_CANON_PRIVATE_LOG_ROOT="$AGENT_CANON_CONTROL_ROOT/agent-canon-log"
  else
    AGENT_CANON_PRIVATE_LOG_ROOT="$(dirname -- "$AGENT_CANON_REPOSITORY_ROOT")/agent-canon-log"
  fi
  _agent_canon_validate_new_path "$default_runtime" "control runtime root"
  _agent_canon_validate_new_path "$AGENT_CANON_PRIVATE_LOG_ROOT" "private log root"
  AGENT_CANON_RUNTIME_ROOT=$default_runtime
  export AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT AGENT_CANON_PRIVATE_LOG_ROOT
}

_agent_canon_prepare_distribution_state() {
  AGENT_CANON_STATE_ROOT="$AGENT_CANON_RUNTIME_ROOT/container-state"
  export AGENT_CANON_STATE_ROOT
  _agent_canon_validate_new_path "$AGENT_CANON_STATE_ROOT" "distribution link state" || return $?
  mkdir -p -m 700 "$AGENT_CANON_RUNTIME_ROOT" "$AGENT_CANON_STATE_ROOT" || return $?
  _agent_canon_ensure_source_sync_state
}

_agent_canon_distribute_external_skills() {
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$(realpath -e -- "$HOME")" || -n "${CODEX_HOME:-}" ]] || return 0
  # shellcheck source=bootstrap/host/lifecycle/external-skills.sh
  source "$AGENT_CANON_REPOSITORY_ROOT/bootstrap/host/lifecycle/external-skills.sh"
  _agent_canon_install_external_skills
}

_agent_canon_distribute_host() {
  [[ "${AGENT_CANON_SUPPRESS_GLOBAL_LINKS:-0}" != 1 ]] || return 0
  local refresh=$1 configure_rtk=$1
  if [[ ! -f "$HOME/.codex/hooks.json" ]] || ! type -P rtk >/dev/null; then configure_rtk=1; fi
  _agent_canon_install_tools gh@latest jq@latest pandoc@latest lychee@latest \
    github:iOfficeAI/OfficeCLI@latest github:vega/vl-convert@latest node@24 rtk@1.3.0 || return $?
  _agent_canon_install_tools npm:markdownlint-cli2@0.17.2 || return $?
  _agent_canon_install_global_links || return $?
  if ((configure_rtk)); then
    _agent_canon_install_rtk ||
      _agent_canon_json_warning rtk_install_deferred "optional host RTK setup did not complete"
  fi
  if ((refresh)); then
    _agent_canon_distribute_external_skills
  fi
}

_agent_canon_distribution_install() {
  local operation=$1
  local -x PATH="$PATH:$HOME/.local/bin"
  if [[ "$operation" == update ]]; then
    _agent_canon_advance_source "$AGENT_CANON_REPOSITORY_ROOT" || return $?
  fi
  _agent_canon_update_native_cli "$operation" || return $?
  _agent_canon_distribute_host 1 || return $?
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"%s","code":"distribution_ready"}\n' "$operation"
}

_agent_canon_scheduler_locked() {
  local action=${1:-status}
  local service_dir=${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user
  local service_path=$service_dir/agent-canon-sync.service
  local timer_path=$service_dir/agent-canon-sync.timer
  case "$action" in
    enable)
      mkdir -p "$service_dir"
      local service_text timer_text
      service_text=$(<"$AGENT_CANON_REPOSITORY_ROOT/bootstrap/host/scheduler/systemd/user/agent-canon-sync.service.in")
      timer_text=$(<"$AGENT_CANON_REPOSITORY_ROOT/bootstrap/host/scheduler/systemd/user/agent-canon-sync.timer.in")
      service_text=${service_text//@BOOTSTRAP@/$AGENT_CANON_REPOSITORY_ROOT/bootstrap.sh}
      service_text=${service_text//@CONTROL_ROOT@/$AGENT_CANON_CONTROL_ROOT}
      timer_text=${timer_text//@ON_BOOT@/300}
      timer_text=${timer_text//@INTERVAL@/900}
      printf '%s\n' "$service_text" > "$service_path"
      printf '%s\n' "$timer_text" > "$timer_path"
      if ! command -v systemctl >/dev/null 2>&1 ||
         ! systemctl --user daemon-reload >/dev/null 2>&1 ||
         ! systemctl --user enable --now agent-canon-sync.timer >/dev/null 2>&1; then
        printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"warning","operation":"scheduler","code":"systemd_user_unavailable","detail":"automatic sync remains manual"}\n' >&2
        return 0
      fi
      printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"scheduler","code":"scheduler_enabled"}\n'
      ;;
    disable)
      if ! command -v systemctl >/dev/null 2>&1 ||
         ! systemctl --user disable --now agent-canon-sync.timer >/dev/null 2>&1; then
        printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"warning","operation":"scheduler","code":"systemd_user_unavailable","detail":"automatic sync remains manual"}\n' >&2
        return 0
      fi
      printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"scheduler","code":"scheduler_disabled"}\n'
      ;;
    status)
      if ! command -v systemctl >/dev/null 2>&1; then
        printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"warning","operation":"scheduler","code":"systemd_user_unavailable"}\n'
        return 0
      fi
      systemctl --user show agent-canon-sync.timer --property=ActiveState,UnitFileState ||
        printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"warning","operation":"scheduler","code":"systemd_user_unavailable"}\n'
      ;;
    uninstall)
      if ! systemctl --user disable --now agent-canon-sync.timer 2>/dev/null; then
        :
      fi
      rm -f -- "$service_path" "$timer_path"
      if ! systemctl --user daemon-reload 2>/dev/null; then
        :
      fi
      printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"scheduler","code":"scheduler_uninstalled"}\n'
      ;;
    *)
      _agent_canon_json_error unsupported_operation "unsupported scheduler operation: $action"
      ;;
  esac
}

_agent_canon_remove_global_links() {
  local home_root
  home_root=$(realpath -e -- "$HOME")
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$home_root" ]] || return 0
  local skills_link="$home_root/.agents/skills"

  local manifest="$AGENT_CANON_STATE_ROOT/global-links.tsv"
  [[ -f "$manifest" && ! -L "$manifest" ]] || return 0
  local key target source extra resolved
  local failures=()
  while IFS=$'\t' read -r key target source extra; do
    case "$key" in
      schema)
        [[ "$target" == agent-canon.global-links.v1 && -z "$source$extra" ]] || {
          _agent_canon_json_error global_links_manifest_invalid \
            "global link manifest schema is invalid"
          return 2
        }
        ;;
      link)
        [[ "$target" != "$skills_link"/* ]] || continue
        [[ -L "$target" && -n "$source" && -z "$extra" ]] || continue
        resolved=$(readlink -f -- "$target" 2>/dev/null || printf '')
        if [[ "$resolved" == "$source" ]]; then
          if ! rm -f -- "$target"; then failures+=("$target"); fi
        fi ;;

      *)
        _agent_canon_json_error global_links_manifest_invalid \
          "global link manifest contains an unknown key: $key"
        return 2
        ;;
    esac
  done < "$manifest"
  if [[ -n "${failures[*]-}" ]]; then
    _agent_canon_json_error uninstall_links_failed "owned global link cleanup failed: ${failures[*]}"
    return 2
  fi
}

_agent_canon_codex_bundle_uninstall_locked() {
  local codex_home=${CODEX_HOME:-$HOME/.codex}
  local bundle_root target expected
  bundle_root=$(realpath -e -- "$AGENT_CANON_REPOSITORY_ROOT") || return $?
  if [[ "$codex_home" == /* && ! -L "$codex_home" ]]; then
    target="$codex_home/AGENTS.md"
    if [[ -L "$target" && "$(readlink -- "$target")" == "$bundle_root/guidance/AGENTS.md" ]]; then
      rm -- "$target" || return $?
    fi
    if [[ ! -L "$codex_home/agents" ]]; then
      for target in "$codex_home"/agents/agent-canon-*.toml; do
        expected="$bundle_root/agents/${target##*/}"
        if [[ -L "$target" && "$(readlink -- "$target")" == "$expected" ]]; then
          rm -- "$target" || return $?
        fi
      done
    fi
  fi
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"codex_bundle_uninstall","code":"owned_links_removed"}\n'
}

_agent_canon_codex_bundle_uninstall() {
  [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]] || {
    _agent_canon_json_error codex_bundle_missing \
      "Codex bundle removal requires a source-free package"
    return 2
  }
  _agent_canon_codex_bundle_uninstall_locked
}

_agent_canon_apply_context_defaults() {
  local config="$HOME/.codex/config.toml"
  local source_config="$AGENT_CANON_REPOSITORY_ROOT/.codex/config.toml"
  if [[ -L "$config" ]]; then
    _agent_canon_json_warning config_link_collision "preserving personal link: $config"
    return 0
  elif [[ ! -e "$config" ]]; then
    (umask 077; touch "$config") || return $?
  fi

  _agent_canon_update_personal_config "$config" --source-config "$source_config"
}

_agent_canon_update_personal_config() {
  local config_source=$1 config_mode config_tmp
  [[ -f "$config_source" && ! -L "$config_source" ]] || {
    _agent_canon_json_error config_source_invalid \
      "personal Codex config is not a regular file: $config_source"
    return 2
  }
  config_mode=$(stat -c '%a' -- "$config_source")
  config_tmp=$(mktemp "${config_source%/*}/.config.toml.context.XXXXXX") || return $?
  if ! {
    if [[ "$2" == --rtk-home ]]; then
      cat -- "$3/.codex/hooks.json" && printf '\0'
    fi
    cat -- "$config_source"
  } | {
    "$(_agent_canon_host_native_cli)" codex-config "${@:2}"
  } > "$config_tmp"; then
    rm -f -- "$config_tmp"
    _agent_canon_json_error config_update_failed \
      "personal Codex settings could not be produced"
    return 2
  fi
  if cmp -s -- "$config_tmp" "$config_source"; then rm -f -- "$config_tmp"; return 0; fi
  if ! chmod "$config_mode" "$config_tmp" ||
    ! mv -f -- "$config_tmp" "$config_source"; then
    rm -f -- "$config_tmp"
    _agent_canon_json_error config_update_failed \
      "managed context defaults could not be written to $config_source"
    return 2
  fi
}

_agent_canon_codex_bundle_install_locked() {
  local records bundle_digest source_commit kind component bundle_path destination metadata
  local codex_home target source parent source_root installed=0
  local source_current source_part
  local bundle_root bundle_container_root
  local -a source_parts=()
  [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]] || {
    _agent_canon_json_error codex_bundle_missing \
      "Codex bundle installation requires a verified source-free package"
    return 2
  }
  bundle_root=$(realpath -e -- "$AGENT_CANON_REPOSITORY_ROOT") || return 2
  [[ -d "$bundle_root" && ! -L "$bundle_root" ]] || {
    _agent_canon_json_error target_root_invalid \
      "Codex bundle root must be a regular directory"
    return 2
  }
  records=$(mktemp "$AGENT_CANON_RUNTIME_ROOT/.codex-bundle-install.XXXXXX") || return $?
  if ! "$(_agent_canon_host_native_cli)" template-bundle verify --root "$bundle_root" --format install-tsv > "$records"; then
    rm -f -- "$records"
    _agent_canon_json_error codex_bundle_invalid \
      "Codex user bundle validation failed"
    return 2
  fi
  source_root=$(realpath -e -- "$AGENT_CANON_REPOSITORY_ROOT") || {
    rm -f -- "$records"
    return 2
  }
  codex_home=${CODEX_HOME:-$HOME/.codex}
  [[ "$codex_home" == /* && ! -L "$codex_home" ]] || {
    rm -f -- "$records"
    _agent_canon_json_error codex_home_invalid \
      "Codex home must be an absolute non-symlink directory"
    return 2
  }
  codex_home=$(realpath -m -- "$codex_home") || {
    rm -f -- "$records"
    return 2
  }
  [[ "$codex_home" != "$source_root" && "$codex_home" != "$source_root"/* ]] || {
    rm -f -- "$records"
    _agent_canon_json_error codex_install_path_invalid \
      "Codex installation root must be outside the source-free bundle"
    return 2
  }
  mkdir -p -- "$codex_home" || { rm -f -- "$records"; return 2; }
  codex_home=$(realpath -e -- "$codex_home") || { rm -f -- "$records"; return 2; }
  [[ "$codex_home" != "$source_root" && "$codex_home" != "$source_root"/* ]] || {
    rm -f -- "$records"
    _agent_canon_json_error codex_install_path_invalid \
      "Codex installation root must be outside the source-free bundle"
    return 2
  }
  local bundle_headers=0
  while IFS=$'\t' read -r kind component bundle_path destination metadata; do
    case "$kind" in
      bundle)
        [[ "$bundle_headers" == 0 && -n "$component" && -n "$bundle_path" &&
           -z "$destination$metadata" ]] || {
          rm -f -- "$records"
          _agent_canon_json_error codex_bundle_invalid \
            "Codex bundle verification record is invalid"
          return 2
        }
        bundle_digest=$component
        source_commit=$bundle_path
        bundle_headers=1
        ;;
      install)
        [[ "$bundle_headers" == 1 ]] || {
          rm -f -- "$records"
          _agent_canon_json_error codex_bundle_invalid \
            "Codex bundle install record is invalid"
          return 2
        }
        case "$component:$bundle_path:$destination" in
          agent:agents/agent-canon-*.toml:codex/agents/agent-canon-*.toml)
            [[ "${bundle_path#agents/}" != */* &&
               "${destination#codex/}" == "agents/${bundle_path#agents/}" ]] || {
              rm -f -- "$records"
              _agent_canon_json_error codex_bundle_invalid \
                "Codex bundle agent path is not a direct child"
              return 2
            }
            ;;
          guidance:guidance/AGENTS.md:codex/AGENTS.md) ;;
          *)
            rm -f -- "$records"
            _agent_canon_json_error codex_bundle_invalid \
              "Codex bundle install path is not canonical"
            return 2
            ;;
        esac
        source="$source_root/$bundle_path"
        source_current=$source_root
        IFS='/' read -r -a source_parts <<< "$bundle_path"
        for source_part in "${source_parts[@]}"; do
          source_current="$source_current/$source_part"
          [[ ! -L "$source_current" ]] || {
            rm -f -- "$records"
            _agent_canon_json_error codex_bundle_invalid \
              "Codex bundle source contains a symlink"
            return 2
          }
        done
        [[ -f "$source" ]] || {
          rm -f -- "$records"
          _agent_canon_json_error codex_bundle_invalid \
            "Codex bundle install source is unavailable"
          return 2
        }
        target="$codex_home/${destination#codex/}"
        parent=${target%/*}
        [[ ! -L "$codex_home" && ! -L "$parent" ]] || {
          rm -f -- "$records"
          _agent_canon_json_error codex_install_path_invalid \
            "Codex installation path contains a symlink"
          return 2
        }
        mkdir -p -- "$parent" || { rm -f -- "$records"; return 2; }
        if [[ -L "$target" && "$(readlink -- "$target")" == "$source" ]]; then
          :
        elif [[ -e "$target" || -L "$target" ]]; then
          _agent_canon_json_warning codex_install_collision "preserving existing Codex path: $target"
          continue
        elif ! ln -sT -- "$source" "$target"; then
          rm -f -- "$records"
          return 2
        fi
        installed=$((installed + 1))
        ;;
      *)
        rm -f -- "$records"
        _agent_canon_json_error codex_bundle_invalid \
          "Codex bundle verification returned an unknown record"
        return 2
        ;;
    esac
  done < "$records"
  rm -f -- "$records"
  [[ "$bundle_headers" == 1 ]] || {
    _agent_canon_json_error codex_bundle_invalid \
      "Codex bundle identity record is missing"
    return 2
  }
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"codex_bundle_install","code":"installed","bundle_digest":"%s","source_commit":"%s","files":%s}\n' \
    "$bundle_digest" "$source_commit" "$installed"
}

_agent_canon_codex_bundle_install() {
  [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]] || {
    _agent_canon_json_error codex_bundle_missing \
      "Codex bundle installation requires a verified source-free package"
    return 2
  }
  _agent_canon_codex_bundle_install_locked
}

# RTK's Codex initializer also writes AGENTS.md. Only publish its hook file.
_agent_canon_init_rtk_hooks() (
  local target=$1 codex_home=$2 scratch
  scratch=$(mktemp -d "$codex_home/.rtk.XXXXXX") || return $?
  trap 'rm -rf -- "$scratch"' EXIT
  mkdir "$scratch/.codex" || return $?
  if [[ -f "$codex_home/hooks.json" ]]; then
    cp -p -- "$codex_home/hooks.json" "$scratch/.codex/hooks.json" || return $?
  fi
  HOME="$scratch" CODEX_HOME="$scratch/.codex" "$target" init -g --codex >/dev/null || return $?
  mv -f -- "$scratch/.codex/hooks.json" "$codex_home/hooks.json"
)

_agent_canon_install_tools() (
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$(realpath -e -- "$HOME")" ]] || return 0
  local bin="$HOME/.local/bin" data="$HOME/.local/share/agent-canon/tools"
  local spec name path manager installer i
  local -a names=() packages=()
  for spec in "$@"; do
    name=${spec%@*}
    case "$name" in
      github:iOfficeAI/OfficeCLI) name=officecli ;;
      github:*) name=${name##*/} ;;
      npm:*) name=${name#npm:} ;;
    esac
    if command -v "$name" >/dev/null; then continue; fi
    names+=("$name")
    packages+=("$spec")
  done
  [[ ${#packages[@]} -gt 0 ]] || return 0
  _agent_canon_validate_new_path "$bin" "tool binary directory" || return $?
  _agent_canon_validate_new_path "$data" "tool directory" || return $?
  mkdir -p -- "$bin" "$data" || return $?
  cd "$data" || return $?
  export MISE_NO_CONFIG=1 MISE_DATA_DIR="$data" MISE_STATE_DIR="$data/state"
  manager=$(type -P mise) || manager="$data/mise"
  if [[ ! -x "$manager" ]]; then
    installer=$(mktemp "$data/.install.XXXXXX") || return $?
    trap 'rm -f -- "$installer"' EXIT
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
      --output "$installer" https://mise.run || return $?
    MISE_INSTALL_PATH="$manager" MISE_INSTALL_HELP=0 sh "$installer" || return $?
  fi
  "$manager" install "${packages[@]}" || return $?
  for i in "${!packages[@]}"; do
    name=${names[i]}
    path=$("$manager" which "$name" --tool "${packages[i]}") || return $?
    [[ -x "$path" ]] || return 2
    [[ "$bin/$name" -ef "$path" ]] || ln -sT -- "$path" "$bin/$name" || return $?
  done
)

_agent_canon_install_rtk() {
  local home_root target
  home_root=$(realpath -e -- "$HOME")
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$home_root" ]] || return 0
  target=$(type -P rtk) || return 2
  local config="$home_root/.codex/config.toml"
  local history="$home_root/.local/share/rtk"
  [[ "${CODEX_HOME:-$home_root/.codex}" == "$home_root/.codex" &&
     ! -L "$home_root/.codex/hooks.json" && -f "$config" && ! -L "$config" ]] || return 2
  _agent_canon_init_rtk_hooks "$target" "$home_root/.codex" || return $?
  [[ "$(command -v rtk)" -ef "$target" ]] || {
    _agent_canon_json_warning rtk_path_missing "Add $home_root/.local/bin to the Codex PATH"
    return 2
  }
  _agent_canon_validate_new_path "$history" "RTK history" || return 2
  mkdir -p -m 700 -- "$history" || return $?
  _agent_canon_update_personal_config "$config" --rtk-home "$home_root"
}

_agent_canon_install_global_links() {
  local home_root
  home_root=$(realpath -e -- "$HOME")
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$home_root" ]] || return 0
  local codex_home="$home_root/.codex"
  local source_root="$AGENT_CANON_REPOSITORY_ROOT/.codex/personal"
  local skill_source_root="$source_root/skills"
  local manifest="$AGENT_CANON_STATE_ROOT/global-links.tsv"
  local skills_link="$home_root/.agents/skills"
  local link source resolved
  mkdir -p "$home_root/.agents" "$codex_home/agents" || return $?
  printf 'schema\tagent-canon.global-links.v1\n' > "$manifest" || return $?
  if [[ ! -d "$skill_source_root" || -L "$skill_source_root" ]]; then
    _agent_canon_json_warning skill_source_missing "skills setup deferred for unavailable source: $skill_source_root"
  elif [[ ! -e "$skills_link" && ! -L "$skills_link" ]]; then
    ln -s -- "$skill_source_root" "$skills_link" || return $?
  elif [[ ! -L "$skills_link" || ! "$skills_link" -ef "$skill_source_root" ]]; then
    _agent_canon_json_warning skill_link_collision "preserving existing skills: $skills_link"
  fi
  if [[ -L "$skills_link" && "$skills_link" -ef "$skill_source_root" ]]; then
    printf 'link\t%s\t%s\n' "$skills_link" "$skill_source_root" >> "$manifest"
  fi
  for source in "$AGENT_CANON_REPOSITORY_ROOT/.codex/agents"/*.toml; do
    [[ -f "$source" && ! -L "$source" ]] || continue
    link="$home_root/.codex/agents/${source##*/}"
    if [[ -L "$link" ]]; then
      resolved=$(readlink -f -- "$link" 2>/dev/null || printf '')
      [[ "$resolved" == "$(realpath -e -- "$source")" ]] || continue
    elif [[ -e "$link" ]]; then
      continue
    else
      ln -s -- "$source" "$link"
    fi
    printf 'link\t%s\t%s\n' "$link" "$source" >> "$manifest"
  done
  _agent_canon_apply_context_defaults
}

_agent_canon_remove_guidance() {
  local config="$HOME/.codex/config.toml"
  if [[ "$AGENT_CANON_CONTROL_ROOT" == "$(realpath -e -- "$HOME")" && -f "$config" && ! -L "$config" ]]; then
    _agent_canon_update_personal_config "$config" --remove-guidance ||
      _agent_canon_json_warning guidance_deferred "Personal Codex settings retained during uninstall"
  fi
}

bootstrap_host_entrypoint() {
  local repository_root=$1
  local -x GIT_TERMINAL_PROMPT=0 GH_PROMPT_DISABLED=1
  shift
  local repository_request=$repository_root
  AGENT_CANON_REPOSITORY_ROOT=
  AGENT_CANON_SOURCE_FREE_BUNDLE=0
  AGENT_CANON_CONTROL_ROOT=
  AGENT_CANON_CONTROL_ROOT_REQUEST=
  local -a command_args=()
  local help_scope=
  while (($#)); do
    if [[ "$1" == -- ]]; then
      command_args+=("$@")
      break
    fi
    case "$1" in
      --repository-root) [[ $# -ge 2 ]] || _agent_canon_json_error argument_missing "$1"; repository_request=$2; shift 2 ;;
      --control-parent-root) [[ $# -ge 2 ]] || _agent_canon_json_error argument_missing "$1"; AGENT_CANON_CONTROL_ROOT_REQUEST=$2; shift 2 ;;
      --help|-h)
        if ((${#command_args[@]} == 0)); then
          help_scope=top
        elif [[ -z "$help_scope" ]]; then
          help_scope=operation
        fi
        command_args+=("$1")
        shift
        ;;
      --*) _agent_canon_json_error argument_invalid "unsupported bootstrap option"; return 2 ;;
      *) command_args+=("$1"); shift ;;
    esac
  done
  if [[ -n "$help_scope" ]]; then
    if [[ "$help_scope" == top || ${#command_args[@]} -eq 0 ]]; then
      _agent_canon_usage
      return 0
    fi
    case "${command_args[0]}" in
      install|update|status|uninstall|sync|scheduler|codex)
        _agent_canon_operation_usage "${command_args[0]}"
        return 0
        ;;
      *)
        _agent_canon_usage
        return 0
        ;;
    esac
  fi
  if ! AGENT_CANON_REPOSITORY_ROOT=$(CDPATH= cd -- "$repository_request" && pwd -P); then
    _agent_canon_json_error repository_root_invalid "repository root is not an existing directory"
  fi
  if [[ -f "$AGENT_CANON_REPOSITORY_ROOT/codex-user-bundle.json" &&
        ! -L "$AGENT_CANON_REPOSITORY_ROOT/codex-user-bundle.json" ]] &&
     grep -Fq '"schema": "agent-canon.codex-user-bundle.v1"' \
       "$AGENT_CANON_REPOSITORY_ROOT/codex-user-bundle.json"; then
    AGENT_CANON_SOURCE_FREE_BUNDLE=1
  fi
  if [[ -n "${AGENT_CANON_CONTROL_ROOT_REQUEST:-}" ]]; then
    if ! AGENT_CANON_CONTROL_ROOT=$(CDPATH= cd -- "$AGENT_CANON_CONTROL_ROOT_REQUEST" && pwd -P); then
      _agent_canon_json_error control_root_invalid "control parent root is not an existing directory"
    fi
  fi
  [[ -n "$AGENT_CANON_CONTROL_ROOT" ]] || _agent_canon_json_error control_root_required "--control-parent-root is required"
  [[ ${#command_args[@]} -gt 0 ]] || { _agent_canon_usage >&2; return 64; }
  local operation=${command_args[0]}
  if [[ "${AGENT_CANON_SOURCE_FREE_BUNDLE:-0}" == 1 ]]; then
    case "$operation" in
      codex)
        case "${command_args[1]:-}" in
          bundle-install|bundle-uninstall) ;;
          *) _agent_canon_json_error source_free_bundle_operation_unsupported \
            "source-free user bundles expose only Codex bundle lifecycle operations"; return 2 ;;
        esac
        ;;
      status|uninstall) ;;
      *) _agent_canon_json_error source_free_bundle_operation_unsupported \
        "source-free user bundle cannot run source-update or catalog operations"; return 2 ;;
    esac
  fi
  _agent_canon_validate_roots
  if [[ "$operation" == status ]]; then
    printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"status","runtime_root":"%s","source_sync":%s}\n' \
      "$AGENT_CANON_RUNTIME_ROOT" "$(_agent_canon_source_sync_json)"
    return 0
  fi
  export AGENT_CANON_REPOSITORY_ROOT AGENT_CANON_SOURCE_FREE_BUNDLE \
    AGENT_CANON_CONTROL_ROOT AGENT_CANON_RUNTIME_ROOT
  if [[ ( "$operation" == install || "$operation" == update ) && ${#command_args[@]} -eq 1 ]] ||
     [[ "$operation" == sync || "$operation" == scheduler ]] ||
     [[ "$operation" == codex && ( "${command_args[1]:-}" == bundle-install || "${command_args[1]:-}" == bundle-uninstall ) ]] ||
     [[ "$operation" == uninstall ]]; then
    _agent_canon_prepare_distribution_state || return $?
    case "$operation" in
      install|update) _agent_canon_distribution_install "$operation"; return $? ;;
      sync) [[ ${#command_args[@]} -eq 1 ]] || { _agent_canon_json_error argument_invalid "unsupported sync argument"; return 2; }; _agent_canon_sync_operation; return $? ;;
      scheduler) _agent_canon_scheduler_locked "${command_args[1]:-status}"; return $? ;;
      codex)
        [[ ${#command_args[@]} -eq 2 ]] || return 2
        if [[ "${command_args[1]}" == bundle-install ]]; then
          _agent_canon_codex_bundle_install
        else
          _agent_canon_codex_bundle_uninstall
        fi
        return $? ;;
      uninstall)
        _agent_canon_scheduler_locked uninstall || true
        _agent_canon_remove_guidance
        _agent_canon_remove_global_links
        return $? ;;
    esac
  fi
  _agent_canon_json_error unsupported_operation "unsupported bootstrap operation: $operation"
}
