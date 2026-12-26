#!/usr/bin/env bash
# @dependency-start
# contract agent-runtime
# responsibility Acquires registered vendor skills during host installation and update.
# downstream implementation entrypoint.sh installs the registered skill packs
# downstream implementation ../../../tests/bootstrap/external_skills.sh validates host distribution
# @dependency-end

_agent_canon_external_skills() (
  local home_dir=${CODEX_HOME:-$HOME/.codex} source_root skills_root lock stage
  local provider=${1:-} remote revision checkout skill target expected output_key=external-skill
  local -a requested=() retired=() installable=()
  case "$provider" in
    lean)
      remote=https://github.com/leanprover/skills.git
      output_key=lean-skill
      requested=(lean-proof lean-setup)
      ;;
    imozuru) remote=https://github.com/MaryCache/imozuru.git; requested=(imozuru imogui) ;;
    yomiyasu) remote=https://github.com/nanaism/yomiyasu.git; requested=(yomiyasu) ;;
    nature-figure) remote=https://github.com/Yuan1z0825/nature-skills.git; requested=(nature-figure nature-shared) ;;
    research-scholar) remote=https://github.com/Yash-Kavaiya/research-scholar-agent-skills.git ;;
    officecli) remote=https://github.com/iOfficeAI/OfficeCLI.git; requested=(officecli) ;;
    anthropic)
      remote=https://github.com/anthropics/skills.git
      requested=(mcp-builder frontend-design webapp-testing theme-factory)
      ;;
    *) _agent_canon_json_error argument_invalid "unknown external skill provider: $provider"; return 2 ;;
  esac
  unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR
  if [[ "$home_dir" != /* || -L "$home_dir" ]]; then
    _agent_canon_json_error codex_home_invalid "Codex home must be an absolute non-symlink directory"
    return 2
  fi
  mkdir -p -- "$home_dir" || return 2
  home_dir=$(cd -- "$home_dir" && pwd -P) || return 2
  source_root=$home_dir/.agent-canon-$provider-skills
  skills_root=$home_dir/skills
  if [[ -L "$source_root" || -L "$skills_root" ]]; then
    _agent_canon_json_error codex_home_invalid "External skill roots must not be symlinks"
    return 2
  fi
  mkdir -p -- "$source_root" "$skills_root" || return 2
  # Kernel locks are released on process exit, including interrupted upgrades.
  if command -v flock >/dev/null 2>&1; then
    exec 9<"$source_root" || return 2
    flock -n 9 || { _agent_canon_json_error external_skills_busy "another update is active"; return 2; }
    lock=$(mktemp -d "$source_root/.stage.XXXXXX") || return 2
  else
    lock=$source_root/.update-lock
    mkdir -- "$lock" || { _agent_canon_json_error external_skills_busy "skill update locked"; return 2; }
  fi
  trap 'rm -rf -- "$lock"' EXIT
  stage=$lock/source

  if [[ -e "$source_root/current" || -L "$source_root/current" ]]; then
    checkout=$(readlink "$source_root/current" 2>/dev/null || :)
    if [[ ! "$checkout" =~ ^[0-9a-f]{40}$ || ! -d "$source_root/$checkout/.git" || -L "$source_root/$checkout" ||
      "$(git -C "$source_root/$checkout" config --get remote.origin.url)" != "$remote" ||
      "$(git -C "$source_root/$checkout" rev-parse HEAD)" != "$checkout" ||
      -n "$(git -C "$source_root/$checkout" status --porcelain --untracked-files=all)" ]]; then
      _agent_canon_json_error external_skill_source_modified "preserving changed external skill source"
      return 2
    fi
  fi

  # Only stage files from the registered upstream; never run upstream scripts.
  git -c core.hooksPath=/dev/null clone --quiet --depth 1 -- "$remote" "$stage" || return 2
  revision=$(git -C "$stage" rev-parse HEAD) || return 2
  [[ "$revision" =~ ^[0-9a-f]{40}$ ]] || return 2
  if [[ "$provider" == research-scholar ]]; then
    # Discover the upstream bundle rather than freeze its skill list.
    for target in "$stage"/skills/*/SKILL.md; do
      [[ -f "$target" ]] || continue
      skill=${target%/SKILL.md}
      requested+=("${skill##*/}")
    done
    if [[ ${#requested[@]} -eq 0 ]]; then
      _agent_canon_json_error external_skill_upstream_invalid "upstream contains no skills"
      return 2
    fi
    for target in "$skills_root"/*; do
      skill=${target##*/}
      [[ "$(readlink "$target" 2>/dev/null || :)" == "$source_root/current/skills/$skill" ]] || continue
      [[ -f "$stage/skills/$skill/SKILL.md" ]] || retired+=("$target")
    done
  fi
  for skill in "${requested[@]}"; do
    target=$skills_root/$skill
    expected=$source_root/current/skills/$skill
    if [[ ( -e "$target" || -L "$target" ) && "$(readlink "$target" 2>/dev/null || :)" != "$expected" ]]; then
      _agent_canon_json_warning external_skill_collision "preserving separately installed skill: $skill"
      continue
    fi
    installable+=("$skill")
  done
  for skill in ${installable[@]+"${installable[@]}"}; do
    if [[ ! -f "$stage/skills/$skill/SKILL.md" || -L "$stage/skills/$skill" || -L "$stage/skills/$skill/SKILL.md" ]]; then
      _agent_canon_json_error external_skill_upstream_invalid "upstream skill was not found: $skill"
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
    _agent_canon_json_error external_skill_source_modified "preserving existing external skill revision directory"
    return 2
  fi
  ln -s -- "$revision" "$lock/current" || return 2
  mv -fT -- "$lock/current" "$source_root/current" || return 2
  for target in ${retired[@]+"${retired[@]}"}; do
    [[ "$(readlink "$target" 2>/dev/null || :)" == "$source_root/current/skills/${target##*/}" ]] || continue
    rm -- "$target" || return 2
  done
  for skill in ${installable[@]+"${installable[@]}"}; do
    target=$skills_root/$skill
    expected=$source_root/current/skills/$skill
    if [[ ! -L "$target" ]]; then
      ln -sT -- "$expected" "$target" || return 2
    fi
    [[ "$(readlink "$target")" == "$expected" && -f "$target/SKILL.md" ]] || return 2
    printf '%s=%s revision=%s\n' "$output_key" "$skill" "$revision"
  done
)

_agent_canon_install_external_skills() {
  local provider rc=0
  # Host installation and update use the same registered set, not per-pack options.
  for provider in lean imozuru yomiyasu nature-figure research-scholar officecli anthropic; do
    _agent_canon_external_skills "$provider" || rc=$?
  done
  return "$rc"
}
