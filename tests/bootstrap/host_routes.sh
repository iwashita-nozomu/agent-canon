#!/usr/bin/env bash
# Exercise the host distribution entry point.
set -euo pipefail
source "$(dirname "$0")/../../bootstrap/host/lifecycle/entrypoint.sh"
bash "$(dirname "$0")/external_skills.sh"
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
mkdir "$sandbox/control"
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
