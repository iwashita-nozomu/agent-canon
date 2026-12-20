#!/usr/bin/env bash
# @dependency-start
# contract agent-runtime
# responsibility Acquires official Lean Agent Skills on explicit host request.
# downstream implementation entrypoint.sh dispatches the host-only action
# downstream implementation ../../../tests/bootstrap/lean_skills.sh validates installation and update
# @dependency-end

_agent_canon_lean_skills() (
  local home_dir=${CODEX_HOME:-$HOME/.codex} source_root skills_root lock stage
  local remote=https://github.com/leanprover/skills.git revision checkout skill target expected
  local -a requested=(lean-proof)
  unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR
  case "${*:-}" in
    '') ;;
    --with-setup) requested+=(lean-setup) ;;
    *) _agent_canon_json_error argument_invalid "codex lean-skills accepts only --with-setup"; return 2 ;;
  esac
  if [[ "$home_dir" != /* || -L "$home_dir" ]]; then
    _agent_canon_json_error codex_home_invalid "Codex home must be an absolute non-symlink directory"
    return 2
  fi
  mkdir -p -- "$home_dir" || return 2
  home_dir=$(cd -- "$home_dir" && pwd -P) || return 2
  source_root=$home_dir/.agent-canon-lean-skills
  skills_root=$home_dir/skills
  if [[ -L "$source_root" || -L "$skills_root" ]]; then
    _agent_canon_json_error codex_home_invalid "Lean skill roots must not be symlinks"
    return 2
  fi
  mkdir -p -- "$source_root" "$skills_root" || return 2
  lock=$source_root/.update-lock
  if ! mkdir -- "$lock"; then
    _agent_canon_json_error lean_skills_busy "another update is active or previous update lock needs review"
    return 2
  fi
  trap 'rm -rf -- "$lock"' EXIT
  stage=$lock/source

  # An already-managed optional skill updates with the same checkout.
  if [[ "$(readlink "$skills_root/lean-setup" 2>/dev/null || :)" == "$source_root/current/skills/lean-setup" && ${#requested[@]} == 1 ]]; then
    requested+=(lean-setup)
  fi
  for skill in "${requested[@]}"; do
    target=$skills_root/$skill
    expected=$source_root/current/skills/$skill
    if [[ ( -e "$target" || -L "$target" ) && "$(readlink "$target" 2>/dev/null || :)" != "$expected" ]]; then
      _agent_canon_json_error lean_skill_collision "preserving separately installed skill: $skill"
      return 2
    fi
  done
  if [[ -e "$source_root/current" || -L "$source_root/current" ]]; then
    checkout=$(readlink "$source_root/current" 2>/dev/null || :)
    if [[ ! "$checkout" =~ ^[0-9a-f]{40}$ || ! -d "$source_root/$checkout/.git" || -L "$source_root/$checkout" ||
      "$(git -C "$source_root/$checkout" config --get remote.origin.url)" != "$remote" ||
      "$(git -C "$source_root/$checkout" rev-parse HEAD)" != "$checkout" ||
      -n "$(git -C "$source_root/$checkout" status --porcelain --untracked-files=all)" ]]; then
      _agent_canon_json_error lean_skill_source_modified "preserving changed Lean skill source"
      return 2
    fi
  fi

  # Only stage files from the official repository; never run upstream scripts.
  git -c core.hooksPath=/dev/null clone --quiet --depth 1 --branch main -- "$remote" "$stage" || return 2
  revision=$(git -C "$stage" rev-parse HEAD) || return 2
  [[ "$revision" =~ ^[0-9a-f]{40}$ ]] || return 2
  for skill in "${requested[@]}"; do
    if [[ ! -f "$stage/skills/$skill/SKILL.md" || -L "$stage/skills/$skill" || -L "$stage/skills/$skill/SKILL.md" ]]; then
      _agent_canon_json_error lean_skill_upstream_invalid "official skill was not found: $skill"
      return 2
    fi
  done
  checkout=$source_root/$revision
  if [[ ! -e "$checkout" && ! -L "$checkout" ]]; then
    mv -- "$stage" "$checkout" || return 2
  elif [[ ! -d "$checkout/.git" || -L "$checkout" ||
    "$(git -C "$checkout" config --get remote.origin.url)" != "$remote" ||
    "$(git -C "$checkout" rev-parse HEAD)" != "$revision" ||
    -n "$(git -C "$checkout" status --porcelain --untracked-files=all)" ]]; then
    _agent_canon_json_error lean_skill_source_modified "preserving existing Lean skill revision directory"
    return 2
  fi
  ln -s -- "$revision" "$lock/current" || return 2
  mv -fT -- "$lock/current" "$source_root/current" || return 2
  for skill in "${requested[@]}"; do
    target=$skills_root/$skill
    expected=$source_root/current/skills/$skill
    if [[ ! -L "$target" ]]; then
      ln -sT -- "$expected" "$target" || return 2
    fi
    [[ "$(readlink "$target")" == "$expected" && -f "$target/SKILL.md" ]] || return 2
    printf 'lean-skill=%s revision=%s\n' "$skill" "$revision"
  done
)
