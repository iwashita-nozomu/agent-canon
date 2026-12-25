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
usage: bootstrap.sh [--repository-root PATH] --control-parent-root PATH
                    [--manifest PATH] OPERATION [OPTIONS]

OPERATION: install | update | status | uninstall | sync | scheduler | codex

Source-backed lifecycle operations use Git; source-free Codex bundles use the
packaged host adapter. Existing legacy volumes are not managed by this distribution.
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
  local legacy_path="$AGENT_CANON_RUNTIME_ROOT/source-sync.json"
  mkdir -p -- "$state_dir"
  if [[ ! -e "$state_path" && ! -L "$state_path" && -f "$legacy_path" && ! -L "$legacy_path" ]]; then
    mv -f -- "$legacy_path" "$state_path" ||
      _agent_canon_json_error source_sync_state_migration_failed \
        "legacy source-sync state could not be moved into the canonical directory"
  fi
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
  local managed_link="$home_root/.local/bin/agent-canon"
  local native_root="$home_root/.local/share/agent-canon/native"
  [[ -L "$managed_link" ]] || return 0
  local current package current_version target binary_name
  current=$(readlink "$managed_link")
  case "$current" in
    "$native_root"/v*/agent-canon-*/bin/agent-canon|"$native_root"/v*/agent-canon-*/bin/agent-canon.exe) ;;
    *) return 0 ;;
  esac
  _agent_canon_validate_new_path "$native_root" "native install root"
  _agent_canon_validate_new_path "${current%/*}" "installed native directory"
  [[ -f "$current" && ! -L "$current" && -x "$current" ]] || { _agent_canon_json_error native_update_unavailable "installed native verifier is unavailable"; exit 2; }
  package=${current%/bin/*}
  current_version=${package%/*}
  current_version=${current_version##*/}
  current_version=${current_version#v}
  package=${package##*/}
  [[ "$package" == "agent-canon-${current_version}-"* ]] || return 0
  target=${package#"agent-canon-${current_version}-"}
  binary_name=${current##*/}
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
  _agent_canon_validate_new_path "$destination" "native release destination"
  if [[ "$current" == "$destination/bin/$binary_name" ]]; then
    printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"native_update","code":"up_to_date","version":"%s"}\n' "$version"
    return 0
  fi
  if ! git -C "$AGENT_CANON_REPOSITORY_ROOT" rev-parse --verify --quiet "refs/tags/$tag^{commit}" >/dev/null; then
    git -C "$AGENT_CANON_REPOSITORY_ROOT" fetch origin tag "$tag"
  fi
  local suffix observed_version
  # Subshell-owned paths remain available to Bash 3's EXIT handler.
  native_update_stage= native_update_link_stage=
  trap '[[ -z "$native_update_stage" || ! -d "$native_update_stage" ]] || rm -r -- "$native_update_stage"; [[ -z "$native_update_link_stage" || ! -d "$native_update_link_stage" ]] || rm -r -- "$native_update_link_stage"' EXIT
  native_update_stage=$(mktemp -d "$native_root/.update.XXXXXX")
  mkdir "$native_update_stage/assets" "$native_update_stage/unpacked"
  for suffix in tar.gz tar.gz.sha256 zip zip.sha256; do
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' \
      --output "$native_update_stage/assets/$package_name.$suffix" \
      "https://github.com/iwashita-nozomu/agent-canon/releases/download/$tag/$package_name.$suffix"
  done
  # Compare checksum output for the known archive names.
  (
    cd "$native_update_stage/assets"
    if [[ "$(uname -s)" == Darwin ]]; then
      shasum -a 256 "$package_name.tar.gz" "$package_name.zip"
    else
      sha256sum "$package_name.tar.gz" "$package_name.zip"
    fi | cmp -- - <(cat "$package_name.tar.gz.sha256" "$package_name.zip.sha256")
  )
  "$current" template-bundle native-verify \
    --source-root "$AGENT_CANON_REPOSITORY_ROOT" --source-ref "refs/tags/$tag" \
    --root "$native_update_stage/assets" --target "$target"
  tar -xzf "$native_update_stage/assets/$package_name.tar.gz" -C "$native_update_stage/unpacked"
  observed_version=$("$native_update_stage/unpacked/$package_name/bin/$binary_name" --version)
  [[ "$observed_version" == "agent-canon $version" ]] || {
    _agent_canon_json_error native_release_invalid "downloaded executable version differs from its release"
    exit 2
  }
  if [[ -e "$destination" ]]; then
    diff -qr -- "$native_update_stage/unpacked/$package_name" "$destination"
  else
    mkdir -p "$native_root/$tag"
    mv -- "$native_update_stage/unpacked/$package_name" "$native_root/$tag/"
  fi
  [[ -L "$managed_link" && "$(readlink "$managed_link")" == "$current" ]] || {
    _agent_canon_json_error native_install_changed "active native installation changed during download"
    exit 2
  }
  native_update_link_stage=$(mktemp -d "${managed_link%/*}/.agent-canon-update.XXXXXX")
  ln -s "$destination/bin/$binary_name" "$native_update_link_stage/agent-canon"
  mv -f -- "$native_update_link_stage/agent-canon" "$managed_link"
  printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"native_update","code":"updated","version":"%s"}\n' "$version"
)

_agent_canon_sync_operation() (
  # The scheduler advances source and drains each existing archive owner in
  # one serialized host run.  A source-update failure does not suppress
  # delivery of already-pending runtime artifacts.
  set +e
  local install_root=${AGENT_CANON_REPOSITORY_ROOT:-}
  local source_rc=0 native_rc=0 hook_rc=0 archive_rc=0
  local previous_head current_head
  local sync_index=1 sync_token
  while ((sync_index < ${#command_args[@]})); do
    sync_token=${command_args[sync_index]}
    case "$sync_token" in
      sync) ;;
      --install-root=*) install_root=${sync_token#--install-root=} ;;
      --install-root)
        ((sync_index += 1))
        [[ "$sync_index" -lt "${#command_args[@]}" ]] || {
          _agent_canon_source_sync_failure argument_missing "--install-root requires a value"
          exit 2
        }
        install_root=${command_args[sync_index]}
        ;;
      --remote=*) ;;
      --branch=*) ;;
      --remote|--branch)
        ((sync_index += 1))
        [[ "$sync_index" -lt "${#command_args[@]}" ]] || {
          _agent_canon_source_sync_failure argument_missing "$sync_token requires a value"
          exit 2
        }
        ;;
      *)
        _agent_canon_source_sync_failure argument_invalid "unsupported sync argument"
        exit 2
        ;;
    esac
    ((sync_index += 1))
  done
  AGENT_CANON_REPOSITORY_ROOT=$install_root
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
  if ((source_rc == 0)); then
    if [[ "${AGENT_CANON_SUPPRESS_GLOBAL_LINKS:-0}" != 1 ]]; then
      _agent_canon_install_global_links "" || source_rc=$?
      if [[ "$previous_head" != "$current_head" ]]; then
        _agent_canon_distribute_external_skills || source_rc=$?
      fi
    fi
    if ! _agent_canon_scheduler_locked enable; then
      _agent_canon_json_warning systemd_user_unavailable "automatic sync remains manual"
    fi
  fi

  local archive_cli
  archive_cli=$(_agent_canon_host_native_cli)
  if [[ -x "$archive_cli" ]]; then
    "$archive_cli" runtime-log-archive-git \
      --source-root "$install_root" \
      --canon-root "$install_root" \
      --archive-root "$AGENT_CANON_PRIVATE_LOG_ROOT" \
      --runtime-root "$AGENT_CANON_RUNTIME_ROOT" \
      --remote "${AGENT_CANON_LOG_REMOTE:-git@github.com:iwashita-nozomu/agent-canon-log.git}" \
      sync --include-main-evals || hook_rc=$?
  else
    _agent_canon_json_error runtime_archive_unavailable \
      "runtime archive owner is unavailable for scheduled hook delivery"
    hook_rc=2
  fi

  # Legacy volumes are not opened, exported, or cleared by ordinary sync.
  # Explicit migration with the old version is a separate archive-owner task.
  ((hook_rc == 0)) || archive_rc=$hook_rc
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
    fi
    if [[ -e "$current" && ! -d "$current" ]]; then
      _agent_canon_json_error path_not_directory "$field component is not a directory: $current"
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
  _agent_canon_validate_new_path "$AGENT_CANON_RUNTIME_ROOT/host-state" "host state" || return $?
  mkdir -p -m 700 "$AGENT_CANON_RUNTIME_ROOT" "$AGENT_CANON_RUNTIME_ROOT/host-state" "$AGENT_CANON_STATE_ROOT" || return $?
  _agent_canon_ensure_source_sync_state
}

_agent_canon_distribute_external_skills() {
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$(realpath -e -- "$HOME")" || -n "${CODEX_HOME:-}" ]] || return 0
  # shellcheck source=bootstrap/host/lifecycle/external-skills.sh
  source "$AGENT_CANON_REPOSITORY_ROOT/bootstrap/host/lifecycle/external-skills.sh"
  _agent_canon_install_external_skills
}

_agent_canon_distribution_install() {
  local operation=$1
  if [[ "$operation" == update ]]; then
    _agent_canon_advance_source "$AGENT_CANON_REPOSITORY_ROOT" || return $?
    _agent_canon_update_native_cli || return $?
  fi
  local -x PATH="$PATH:$HOME/.local/bin"
  if [[ "${AGENT_CANON_SUPPRESS_GLOBAL_LINKS:-0}" != 1 ]]; then
    _agent_canon_install_global_links "" || return $?
    _agent_canon_distribute_external_skills || return $?
    _agent_canon_install_rtk "" ||
      _agent_canon_json_warning rtk_install_deferred "optional host RTK setup did not complete"
  fi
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
      service_text=${service_text//@INSTALL_ROOT@/$AGENT_CANON_REPOSITORY_ROOT}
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
  # The manifest owns the complete directory link. Never traverse it while
  # removing legacy per-skill records: doing so would delete canonical source.
  local manifest="$AGENT_CANON_STATE_ROOT/global-links.tsv"
  [[ -f "$manifest" && ! -L "$manifest" ]] || return 0
  local key target source mode legacy_field resolved config_tmp
  local failures=()
  while IFS=$'\t' read -r key target source mode legacy_field; do
    case "$key" in
      schema)
        [[ "$target" == agent-canon.global-links.v1 && -z "$source$mode$legacy_field" ]] || {
          _agent_canon_json_error global_links_manifest_invalid \
            "global link manifest schema is invalid"
          return 2
        }
        ;;
      link)
        [[ "$target" != "$skills_link"/* ]] || continue
        [[ -L "$target" && -n "$source" && -z "$mode$legacy_field" ]] || continue
        resolved=$(readlink -f -- "$target" 2>/dev/null || printf '')
        if [[ "$resolved" == "$source" ]]; then
          if ! rm -f -- "$target"; then failures+=("$target"); fi
        fi ;;
      config)
        [[ "$target" == "$home_root/.codex/config.toml" && -L "$target" && -f "$source" && "$mode" =~ ^[0-7]{3,4}$ ]] || continue
        resolved=$(readlink -f -- "$target" 2>/dev/null || printf '')
        if [[ "$resolved" == "$source" ]]; then
          if ! config_tmp=$(mktemp "$home_root/.codex/.config.toml.restore.XXXXXX"); then
            failures+=("$target")
          elif ! cp --preserve=mode,timestamps -- "$source" "$config_tmp" ||
               ! chmod "$mode" "$config_tmp" ||
               ! mv -f -- "$config_tmp" "$target"; then
            rm -f -- "$config_tmp"
            failures+=("$target")
          fi
        fi ;;
      bundle-file) ;;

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
  local bundle_root target expected target_digest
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
  local container=$1 config="$HOME/.codex/config.toml" legacy="$AGENT_CANON_REPOSITORY_ROOT/.codex/personal/config.toml"
  local stage market="$HOME/.codex/agent-canon-hooks" plugin=agent-canon@agent-canon-user-bundle
  local source_config="$AGENT_CANON_REPOSITORY_ROOT/.codex/config.toml"
  local marketplace=
  if [[ -L "$config" ]]; then
    [[ "$(readlink -f -- "$config")" == "$legacy" ]] || {
      _agent_canon_json_warning config_link_collision "preserving personal link: $config"
      return 0
    }
    stage=$(mktemp "$HOME/.codex/.config.toml.XXXXXX") || return $?
    cp --preserve=mode -- "$legacy" "$stage" && mv -fT -- "$stage" "$config" || return 2
  elif [[ ! -e "$config" ]]; then
    (umask 077; touch "$config") || return $?
  fi

  # Refresh the recognized AgentCanon bundle independently of skill installation.
  # A personal skills directory must not retain the retired AgentCanon hook bundle.
  if grep -Fq agent-canon-user-bundle "$config" && command -v codex >/dev/null &&
     CODEX_HOME="$HOME/.codex" codex plugin list --marketplace agent-canon-user-bundle --json |
       jq -e --arg id "$plugin" --arg old "$HOME/.runtime/agent-canon-plugin" --arg new "$market" '
         any(.installed[]; .pluginId == $id and .enabled and .source.source == "local"
           and (.source.path == $old or .source.path == $new))' >/dev/null; then
    mkdir -p "$market/.agents/plugins" "$market/.codex-plugin" "$market/hooks" || return $?
    printf '%s\n' '{"name":"agent-canon-user-bundle","plugins":[{"name":"agent-canon","source":{"source":"local","path":"./"}}]}' > "$market/.agents/plugins/marketplace.json" || return $?
    printf '%s\n' '{"name":"agent-canon","version":"0.1.0","hooks":"./hooks/hooks.json"}' > "$market/.codex-plugin/plugin.json" || return $?
    printf '%s\n' '{"hooks":{}}' > "$market/hooks/hooks.json" || return $?
    marketplace="$market"
  fi
  if command -v ocr >/dev/null 2>&1; then
    (cd "$HOME" && git --version && OCR_NO_UPDATE=1 ocr version) >&2 ||
      _agent_canon_json_warning ocr_unavailable "Optional Open Code Review could not report its version"
  fi
  if [[ -n "$marketplace" ]]; then
    _agent_canon_update_personal_config "$container" "$config" --source-config "$source_config" "$marketplace" || return $?
    CODEX_HOME="$HOME/.codex" codex plugin add "$plugin" >/dev/null
  else
    _agent_canon_update_personal_config "$container" "$config" --source-config "$source_config"
  fi
}

_agent_canon_update_personal_config() {
  local container=$1 config_source=$2 config_mode config_tmp
  [[ -f "$config_source" && ! -L "$config_source" ]] || {
    _agent_canon_json_error config_source_invalid \
      "personal Codex config is not a regular file: $config_source"
    return 2
  }
  config_mode=$(stat -c '%a' -- "$config_source")
  config_tmp=$(mktemp "${config_source%/*}/.config.toml.context.XXXXXX") || return $?
  if ! {
    if [[ "$3" == --rtk-home ]]; then
      cat -- "$4/.codex/hooks.json" && printf '\0'
    fi
    cat -- "$config_source"
  } | {
    "$(_agent_canon_host_native_cli)" codex-config "${@:3}"
  } > "$config_tmp"; then
    rm -f -- "$config_tmp"
    _agent_canon_json_error config_update_failed \
      "personal Codex settings could not be produced"
    return 2
  fi
  if ! chmod "$config_mode" "$config_tmp" ||
    ! mv -f -- "$config_tmp" "$config_source"; then
    rm -f -- "$config_tmp"
    _agent_canon_json_error config_update_failed \
      "managed context defaults could not be written to $config_source"
    return 2
  fi
}

_agent_canon_codex_bundle_install_locked() {
  local container records bundle_digest source_commit kind component bundle_path destination metadata
  local codex_home target source parent source_root installed=0
  local source_current source_part
  local bundle_root bundle_target_digest bundle_container_root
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
    # Remove only the exact formerly distributed AgentCanon commands.
    # Preserve third-party hooks and the native RTK setup.
    jq '
      def old_agent_canon($event):
        (.command // "") as $c |
        $c == ("agent-canon codex-hook " + $event) or
        $c == ("bash \"$(git rev-parse --show-toplevel)/bootstrap.sh\" --control-parent-root \"${AGENT_CANON_CONTROL_PARENT_ROOT:-$HOME}\" codex hook " + $event) or
        $c == ("bash \"${PLUGIN_ROOT}/bootstrap.sh\" --control-parent-root \"${AGENT_CANON_CONTROL_PARENT_ROOT:-${HOME}}\" codex hook " + $event);
      if (.hooks | type) == "object" then
        .hooks |= with_entries(.key as $event |
          if ($event == "UserPromptSubmit" or $event == "PostToolUse") and (.value | type == "array") then
            .value |= map(if (.hooks | type) == "array" and any(.hooks[]; old_agent_canon($event)) then
              .hooks |= map(select(old_agent_canon($event) | not)) | select(.hooks | length > 0)
            else . end)
          else . end)
      else . end
    ' "$codex_home/hooks.json" > "$scratch/.codex/hooks.json" || return $?
  fi
  HOME="$scratch" CODEX_HOME="$scratch/.codex" "$target" init -g --codex >/dev/null || return $?
  mv -f -- "$scratch/.codex/hooks.json" "$codex_home/hooks.json"
)

_agent_canon_install_rtk() {
  local container=$1 home_root target staged
  home_root=$(realpath -e -- "$HOME")
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$home_root" ]] || return 0
  target="$home_root/.local/bin/rtk"
  if [[ ! -e "$target" && ! -L "$target" ]]; then
    mkdir -p -- "$home_root/.local/bin" || return $?
    staged=$(mktemp "$home_root/.local/bin/.rtk-install.XXXXXX") || return $?
      if ! curl --fail --silent --show-error --location --proto '=https' \
        --proto-redir '=https' \
        --output "$staged" https://raw.githubusercontent.com/rtk-ai/rtk/v1.3.0/install.sh ||
         ! RTK_VERSION=v1.3.0 RTK_INSTALL_DIR="$home_root/.local/bin" sh "$staged"; then
        rm -f -- "$staged"
        return 2
      fi
    rm -f -- "$staged"
  fi
  [[ -x "$target" ]] || return 2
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
  _agent_canon_update_personal_config "$container" "$config" --rtk-home "$home_root"
}

_agent_canon_install_global_links() {
  local container=${1:-}
  local home_root
  home_root=$(realpath -e -- "$HOME")
  [[ "$AGENT_CANON_CONTROL_ROOT" == "$home_root" ]] || return 0
  local codex_home="$home_root/.codex"
  local source_root="$AGENT_CANON_REPOSITORY_ROOT/.codex/personal"
  local skill_source_root="$source_root/skills"
  local manifest="$AGENT_CANON_STATE_ROOT/global-links.tsv"
  local skills_link="$home_root/.agents/skills"
  local link source resolved
  [[ -d "$skill_source_root" && ! -L "$skill_source_root" ]] || {
    _agent_canon_json_warning skill_source_missing "skills setup deferred for unavailable source: $skill_source_root"
    return 0
  }
  mkdir -p "$home_root/.agents" "$codex_home/agents"
  # A correct directory link survives ordinary Git updates unchanged.
  if [[ -L "$skills_link" ]]; then
    resolved=$(readlink -f -- "$skills_link" 2>/dev/null || printf '')
    [[ "$resolved" == "$skill_source_root" ]] || {
      _agent_canon_json_warning skill_link_collision "preserving existing skills link: $skills_link"
      _agent_canon_apply_context_defaults "$container"
      return $?
    }
  elif [[ -e "$skills_link" ]]; then
    _agent_canon_json_warning skill_link_collision "preserving existing skills directory: $skills_link"
    _agent_canon_apply_context_defaults "$container"
    return $?
  else
    ln -s -- "$skill_source_root" "$skills_link" || return $?
  fi
  : > "$manifest"
  printf 'schema\tagent-canon.global-links.v1\n' >> "$manifest"
  printf 'link\t%s\t%s\n' "$skills_link" "$skill_source_root" >> "$manifest"

  _agent_canon_apply_context_defaults "$container" || return $?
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
}

_agent_canon_remove_guidance() {
  local config="$HOME/.codex/config.toml"
  if [[ "$AGENT_CANON_CONTROL_ROOT" == "$(realpath -e -- "$HOME")" && -f "$config" && ! -L "$config" ]]; then
    _agent_canon_update_personal_config "$1" "$config" --remove-guidance ||
      _agent_canon_json_warning guidance_deferred "Personal Codex settings retained during uninstall"
  fi
}

bootstrap_host_entrypoint() {
  local repository_root=$1
  shift
  local repository_request=$repository_root
  AGENT_CANON_REPOSITORY_ROOT=
  AGENT_CANON_SOURCE_FREE_BUNDLE=0
  AGENT_CANON_CONTROL_ROOT=
  AGENT_CANON_CONTROL_ROOT_REQUEST=
  AGENT_CANON_MANIFEST=
  AGENT_CANON_IMAGE_REF=
  AGENT_CANON_ACTIVE_IMAGE_ID=
  AGENT_CANON_EXPECTED_IMAGE_ID=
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
      --manifest) [[ $# -ge 2 ]] || _agent_canon_json_error argument_missing "$1"; AGENT_CANON_MANIFEST=$2; shift 2 ;;
      --help|-h)
        if ((${#command_args[@]} == 0)); then
          help_scope=top
        elif [[ -z "$help_scope" ]]; then
          help_scope=operation
        fi
        command_args+=("$1")
        shift
        ;;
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
  local operation=${command_args[0]} image_ref= local_build=0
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
  if [[ "$operation" == sync ]]; then
    local sync_root_index=1
    while ((sync_root_index < ${#command_args[@]})); do
      case "${command_args[sync_root_index]}" in
        --install-root=*) repository_request=${command_args[sync_root_index]#--install-root=} ;;
        --install-root)
          ((sync_root_index += 1))
          [[ "$sync_root_index" -lt "${#command_args[@]}" ]] ||
            _agent_canon_json_error argument_missing "--install-root requires a value"
          repository_request=${command_args[sync_root_index]}
          ;;
      esac
      ((sync_root_index += 1))
    done
    if ! AGENT_CANON_REPOSITORY_ROOT=$(CDPATH= cd -- "$repository_request" && pwd -P); then
      _agent_canon_json_error repository_root_invalid "sync install root is not an existing directory"
    fi
  fi
  if [[ "$operation" == tool || "$operation" == eval || "$operation" == target || "$operation" == exec || "$operation" == template || ( "$operation" == codex && ( "${command_args[1]:-}" == launch || "${command_args[1]:-}" == prepare ) ) ]]; then
    _agent_canon_json_error unsupported_operation "use project commands, native template-bundle, or Codex directly"
    return 2
  fi
  _agent_canon_validate_roots
  if [[ "$operation" == status ]]; then
    local legacy_state=false
    [[ ! -e "$AGENT_CANON_RUNTIME_ROOT/host-state/active-image.tsv" ]] || legacy_state=true
    printf '{"schema":"agent-canon.bootstrap-receipt.v2","status":"ok","operation":"status","managed_runtime":"retired","legacy_state_present":%s,"runtime_root":"%s","source_sync":%s}\n' \
      "$legacy_state" "$AGENT_CANON_RUNTIME_ROOT" "$(_agent_canon_source_sync_json)"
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
      sync) _agent_canon_sync_operation; return $? ;;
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
        _agent_canon_remove_guidance ""
        _agent_canon_remove_global_links
        return $? ;;
    esac
  fi
  _agent_canon_json_error unsupported_operation "managed execution runtime is retired; use native project/CI tools, or the old revision for explicit legacy data migration"
}
