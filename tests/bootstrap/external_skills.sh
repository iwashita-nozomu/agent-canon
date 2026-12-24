#!/usr/bin/env bash
# Local upstream fixtures: no network or user Codex changes.
set -euo pipefail

prepare_external_skill_fixtures() {
  local dir=$1 remote names up name
  mkdir -p "$dir"
  while read -r remote names; do
    up="$dir/${remote#https://github.com/}"
    mkdir -p "$(dirname "$up")"
    git init -q -b main "$up"
    git -C "$up" config user.name Fixture
    git -C "$up" config user.email fixture@example.invalid
    for name in $names; do
      mkdir -p "$up/skills/$name"
      printf '%s\n' '---' "name: $name" "description: fixture $name" '---' > "$up/skills/$name/SKILL.md"
    done
    git -C "$up" add skills
    git -C "$up" commit -qm initial
    git config --file "$dir/gitconfig" --add "url.file://$up.insteadOf" "$remote"
  done <<'PROVIDERS'
https://github.com/leanprover/skills.git lean-proof lean-setup
https://github.com/MaryCache/imozuru.git imozuru imogui
https://github.com/nanaism/yomiyasu.git yomiyasu
https://github.com/Yuan1z0825/nature-skills.git nature-figure nature-shared
https://github.com/Yash-Kavaiya/research-scholar-agent-skills.git paper-search citation-verifier
https://github.com/iOfficeAI/OfficeCLI.git officecli
https://github.com/anthropics/skills.git mcp-builder frontend-design webapp-testing theme-factory
PROVIDERS
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  root=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
  tmp=$(mktemp -d)
  trap 'rm -rf -- "$tmp"' EXIT
  prepare_external_skill_fixtures "$tmp/upstream"
  export CODEX_HOME=$tmp/codex GIT_CONFIG_GLOBAL=$tmp/upstream/gitconfig
  mkdir -p "$CODEX_HOME/skills/officecli"
  printf 'local owner\n' > "$CODEX_HOME/skills/officecli/SKILL.md"
  install() { bash "$root/bootstrap.sh" --control-parent-root "$tmp" install; }
  install
  for skill in "$tmp"/upstream/*/*.git/skills/*; do
    [[ -f "$CODEX_HOME/skills/${skill##*/}/SKILL.md" ]]
  done
  [[ $(cat "$CODEX_HOME/skills/officecli/SKILL.md") == 'local owner' ]]
  up=$tmp/upstream/Yash-Kavaiya/research-scholar-agent-skills.git
  git -C "$up" mv skills/citation-verifier skills/new-skill
  git -C "$up" commit -qm update
  install
  [[ -f "$CODEX_HOME/skills/new-skill/SKILL.md" && ! -L "$CODEX_HOME/skills/citation-verifier" ]]
  printf '\nlocal edit\n' >> "$CODEX_HOME/skills/lean-proof/SKILL.md"
  if install > "$tmp/result" 2> "$tmp/error"; then exit 1; fi
  grep -Fq external_skill_source_modified "$tmp/error"
  grep -Fx 'local edit' "$CODEX_HOME/skills/lean-proof/SKILL.md"
fi
