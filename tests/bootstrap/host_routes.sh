#!/usr/bin/env bash
# Exercise the adapter in one isolated home, with local source and skill remotes.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd -P)
source "$root/bootstrap/host/lifecycle/entrypoint.sh"
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
sandbox=$(realpath "$sandbox")
export HOME="$sandbox/home" CODEX_HOME="$sandbox/home/.codex" XDG_CONFIG_HOME="$sandbox/xdg"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
unset AGENT_CANON_SOURCE_ROOT AGENT_CANON_CONTROL_PARENT_ROOT AGENT_CANON_RUNTIME_ROOT
mkdir -p "$HOME" "$sandbox/control"
bash "$root/tests/bootstrap/external_skills.sh"

host() (bootstrap_host_entrypoint "$root" --control-parent-root "$sandbox/control" "$@")
for operation in install update status sync; do host "$operation" --help >/dev/null; done
[[ ! -e "$sandbox/control/.runtime" ]]
AGENT_CANON_REPOSITORY_ROOT="$root"
AGENT_CANON_SOURCE_FREE_BUNDLE=0
AGENT_CANON_CONTROL_ROOT="$sandbox/control"
_agent_canon_validate_roots
[[ $AGENT_CANON_CONTROL_ROOT == "$sandbox/control" ]]
AGENT_CANON_CONTROL_ROOT="$sandbox/missing"
if _agent_canon_validate_roots 2>"$sandbox/error"; then exit 1; fi
grep -q control_root_invalid "$sandbox/error"

# A linked wrapper must resolve the same source and preserve argument boundaries.
(
  bin="$sandbox/source/tools/bin"
  mkdir -p "$bin" "$HOME/.dotfiles"
  cp "$root/tools/bin/agent-canon" "$bin/"
  ln -s "$bin/agent-canon" "$HOME/.dotfiles/agent-canon"
  unset AGENT_CANON_CONTROL_PARENT_ROOT AGENT_CANON_RUNTIME_ROOT
  export AGENT_CANON_NATIVE_BIN="$sandbox/native"
  cat > "$AGENT_CANON_NATIVE_BIN" <<'SH'
#!/usr/bin/env bash
set -eu
[[ $1 == --version && $2 == 'a value' && $# == 2 ]]
[[ -z ${AGENT_CANON_CONTROL_PARENT_ROOT:-} && -z ${AGENT_CANON_RUNTIME_ROOT:-} ]]
printf '%s\n' "$AGENT_CANON_SOURCE_ROOT"
SH
  chmod +x "$AGENT_CANON_NATIVE_BIN"
  for wrapper in "$bin/agent-canon" "$HOME/.dotfiles/agent-canon"; do
    resolved=$("$wrapper" --version 'a value')
    [[ $resolved == "$sandbox/source" ]]
  done
  [[ ! -e "$sandbox/source/.agent-canon" ]]
)

# Installing and removing managed links preserves user directories, symlinks and system skills.
(
  export AGENT_CANON_CONTROL_ROOT="$HOME" AGENT_CANON_STATE_ROOT="$sandbox/state"
  export AGENT_CANON_REPOSITORY_ROOT="$sandbox/source" AGENT_CANON_RUNTIME_ROOT="$sandbox/runtime"
  skills="$HOME/.agents/skills"
  mkdir -p "$AGENT_CANON_STATE_ROOT" "$AGENT_CANON_RUNTIME_ROOT" "$skills" \
    "$AGENT_CANON_REPOSITORY_ROOT/.codex/personal/skills" "$CODEX_HOME/skills/.system"
  echo personal >"$skills/local"
  echo system >"$CODEX_HOME/skills/.system/SKILL.md"
  echo "model = 'personal'" > "$sandbox/personal.toml"
  ln -s "$sandbox/personal.toml" "$CODEX_HOME/config.toml"
  _agent_canon_install_global_links 2>"$sandbox/warnings"
  grep -q skill_link_collision "$sandbox/warnings"
  grep -q config_link_collision "$sandbox/warnings"
  [[ ! -L $skills && $(< "$skills/local") == personal ]]
  command mv "$skills" "$sandbox/saved"
  ln -s "$sandbox/saved" "$HOME/.agents/foreign"
  _agent_canon_install_global_links 2>"$sandbox/warnings"
  [[ -L $skills && $skills -ef $AGENT_CANON_REPOSITORY_ROOT/.codex/personal/skills ]]
  _agent_canon_remove_global_links
  [[ ! -L $skills && ! -e $skills && $HOME/.agents/foreign -ef $sandbox/saved ]]
  [[ -L $CODEX_HOME/config.toml && $CODEX_HOME/config.toml -ef $sandbox/personal.toml ]]
  [[ $(< "$CODEX_HOME/skills/.system/SKILL.md") == system && $(< "$sandbox/personal.toml") == "model = 'personal'" ]]
)

# Use a real local upstream. A failed fetch still lets the archive delivery run.
(
  export AGENT_CANON_REPOSITORY_ROOT="$sandbox/managed" AGENT_CANON_RUNTIME_ROOT="$sandbox/sync"
  export AGENT_CANON_NATIVE_BIN="$sandbox/delivery" AGENT_CANON_PRIVATE_LOG_ROOT="$sandbox/archive"
  cat > "$AGENT_CANON_NATIVE_BIN" <<'SH'
#!/usr/bin/env bash
[[ $1 == runtime-log-archive-git ]] || exit 1
echo delivered >>"$AGENT_CANON_RUNTIME_ROOT/calls"
SH
  chmod +x "$AGENT_CANON_NATIVE_BIN"
  _agent_canon_scheduler_locked() { :; }
  _agent_canon_distribute_host() { :; }
  _agent_canon_update_native_cli() { :; }
  upstream="$sandbox/upstream"
  git init -q -b main "$upstream"
  commit_source() {
    git -C "$upstream" -c user.name=Fixture -c user.email=test@example.invalid commit --allow-empty -qm sample
  }
  commit_source
  git clone -q "$upstream" "$AGENT_CANON_REPOSITORY_ROOT"
  commit_source
  _agent_canon_sync_operation 2>"$sandbox/sync-log"
  [[ $(git -C "$AGENT_CANON_REPOSITORY_ROOT" rev-parse HEAD) == "$(git -C "$upstream" rev-parse main)" ]]
  command mv "$upstream" "$sandbox/offline"
  rc=0
  _agent_canon_sync_operation 2>"$sandbox/sync-log" || rc=$?
  [[ $rc == 2 && $(wc -l < "$AGENT_CANON_RUNTIME_ROOT/calls") == 2 ]]

  # Exercise failed publication at the file operation, with no test switch in the installer.
  record="$AGENT_CANON_RUNTIME_ROOT/source-sync/source-sync.json"
  [[ -s $record && $(stat -c %a "$record") == 644 && $(stat -c %a "$(dirname "$record")") == 755 ]]
  cp "$record" "$sandbox/previous"
  mv() { return 1; }
  rc=0
  _agent_canon_source_sync_write success updated /source unknown unknown origin unknown main 2026-08-27T00:00:00Z || rc=$?
  [[ $rc == 66 ]]
  cmp "$record" "$sandbox/previous"
)
