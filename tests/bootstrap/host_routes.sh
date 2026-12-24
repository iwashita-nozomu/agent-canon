#!/usr/bin/env bash
# Exercise the public parser and the real generation lock without a Docker daemon.
set -euo pipefail
source "$(dirname "$0")/../../bootstrap/host/lifecycle/entrypoint.sh"
bash "$(dirname "$0")/external_skills.sh"
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
mkdir "$sandbox/control" "$sandbox/control/.runtime" "$sandbox/control/.runtime/host-state"
export AGENT_CANON_DOCKER=fake_docker
fake_docker() { echo "$*" >> "$sandbox/docker"; }
_agent_canon_prepare_host_runtime() { AGENT_CANON_STATE_ROOT="$AGENT_CANON_RUNTIME_ROOT/container-state"; }
_agent_canon_container_name() { echo fixture; }
_agent_canon_use_active_image() { :; }
_agent_canon_validate_existing_container() { :; }
_agent_canon_run_controller() { :; }
_agent_canon_eval_sync_locked() { echo "$1" >> "$sandbox/delivery"; }
_agent_canon_exec_tool_route_locked() { printf '%s\0' "$@" > "$sandbox/argv"; }
_agent_canon_private_feedback_sync_current_locked() { :; }
host() (bootstrap_host_entrypoint "$PWD" --control-parent-root "$sandbox/control" "$@")
host --help | grep -q 'Use project commands'
AGENT_CANON_REPOSITORY_ROOT=$PWD
AGENT_CANON_SOURCE_FREE_BUNDLE=0
AGENT_CANON_CONTROL_ROOT="$sandbox/control"
_agent_canon_validate_roots
[[ $AGENT_CANON_CONTROL_ROOT == "$(cd "$sandbox/control" && pwd -P)" ]]
AGENT_CANON_CONTROL_ROOT="$sandbox/missing"
if _agent_canon_validate_roots 2>"$sandbox/error"; then exit 1; fi
grep -q control_root_invalid "$sandbox/error"
if ! command -v flock >/dev/null; then
  rc=0
  host stop 2>"$sandbox/error" || rc=$?
  [[ $rc == 2 ]]
  grep -q replacement_lock_unavailable "$sandbox/error"
  exit 0
fi
# Retired paths must reject before touching Docker.
for retired in exec template; do
  rc=0
  host "$retired" 2>"$sandbox/error" || rc=$?
  [[ $rc == 2 && ! -e "$sandbox/docker" ]]
done
rc=0
host codex launch --project-root "$sandbox/control" 2>"$sandbox/error" || rc=$?
[[ $rc == 2 && ! -e "$sandbox/docker" ]]
rc=0
host tool run --root "$sandbox/control" quarto -- --version 2>"$sandbox/error" || rc=$?
[[ $rc == 2 && ! -e "$sandbox/docker" ]]
for invalid in '--unknown run' '--run-id one --run-id two' '--run-id' '--run-id --run-id' ''; do
  read -ra options <<< "$invalid"
  rc=0
  host eval sync "${options[@]}" 2>"$sandbox/error" || rc=$?
  [[ $rc == 2 && ! -e "$sandbox/delivery" ]]
done
host eval sync --run-id valid-1
[[ $(cat "$sandbox/delivery") == valid-1 ]]
# Signal the exclusive acquisition attempt before testing contention.
flock() {
  if [[ $1 == -x ]]; then echo ready > "$sandbox/attempt"; fi
  command flock "$@"
}
mkfifo "$sandbox/attempt"
exec 8<>"$sandbox/attempt"
exec 9>"$sandbox/control/.runtime/host-state/replacement.lock"
command flock -s 9
host stop 9>&- &
stop_pid=$!
read -rt 10 marker <&8
[[ $marker == ready && ! -e "$sandbox/docker" ]]
command flock -u 9
wait "$stop_pid"
printf '%s\n' 'container inspect fixture' 'stop --time 10 fixture' 'rm fixture' | cmp - "$sandbox/docker"
