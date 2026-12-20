#!/usr/bin/env bash
# Exercise the host bootstrap entry point against a local official-origin fixture.
set -euo pipefail
root=$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
up=$tmp/upstream
git init -q -b main "$up"
git -C "$up" config user.name Fixture
git -C "$up" config user.email fixture@example.invalid
for name in lean-proof lean-setup; do
  mkdir -p "$up/skills/$name"
  printf '%s\n' '---' "name: $name" "description: test $name" '---' > "$up/skills/$name/SKILL.md"
done
git -C "$up" add skills
git -C "$up" commit -qm initial
export GIT_CONFIG_COUNT=1 GIT_CONFIG_VALUE_0=https://github.com/leanprover/skills.git
export GIT_CONFIG_KEY_0="url.file://$up.insteadOf"
export CODEX_HOME=$tmp/codex AGENT_CANON_DOCKER=$tmp/nonexistent-docker
install() { bash "$root/bootstrap.sh" --control-parent-root "$tmp" codex lean-skills "$@"; }

first=$(git -C "$up" rev-parse HEAD)
install > "$tmp/install-result"
grep -Fx "lean-skill=lean-proof revision=$first" "$tmp/install-result"
[[ -L "$CODEX_HOME/skills/lean-proof" && ! -e "$CODEX_HOME/skills/lean-setup" ]]
install --with-setup > "$tmp/setup-result"
grep -Fx "lean-skill=lean-setup revision=$first" "$tmp/setup-result"
[[ -f "$CODEX_HOME/skills/lean-setup/SKILL.md" ]]
printf '\nlatest\n' >> "$up/skills/lean-proof/SKILL.md"
git -C "$up" add skills
git -C "$up" commit -qm latest
second=$(git -C "$up" rev-parse HEAD)
install > "$tmp/update-result"
grep -Fx "lean-skill=lean-setup revision=$second" "$tmp/update-result"
grep -Fx latest "$CODEX_HOME/skills/lean-proof/SKILL.md"
[[ "$(readlink "$CODEX_HOME/.agent-canon-lean-skills/current")" == "$second" ]]
printf '\nlocal edit\n' >> "$CODEX_HOME/skills/lean-proof/SKILL.md"
if install > "$tmp/output" 2> "$tmp/error"; then exit 1; fi
grep -Fq external_skill_source_modified "$tmp/error"
grep -Fx 'local edit' "$CODEX_HOME/skills/lean-proof/SKILL.md"
export CODEX_HOME=$tmp/separate
mkdir -p "$CODEX_HOME/skills/lean-proof"
printf 'local owner' > "$CODEX_HOME/skills/lean-proof/SKILL.md"
if install > "$tmp/output" 2> "$tmp/error"; then exit 1; fi
grep -Fq external_skill_collision "$tmp/error"
[[ "$(cat "$CODEX_HOME/skills/lean-proof/SKILL.md")" == 'local owner' ]]
[[ ! -e "$tmp/.runtime" ]]

# The source and dependency folders are linked, not copied. Installation does
# not run provider scripts or mutate the working repository.
mkdir -p "$up/skills/imozuru" "$up/skills/imogui"
for name in imozuru imogui; do
  printf '%s\n' '---' "name: $name" "description: fixture" '---' > "$up/skills/$name/SKILL.md"
done
git -C "$up" add skills
git -C "$up" commit -qm companion
export CODEX_HOME=$tmp/external GIT_CONFIG_VALUE_0=https://github.com/MaryCache/imozuru.git
bash "$root/bootstrap.sh" --control-parent-root "$tmp" codex external-skills imozuru > "$tmp/external-result"
for name in imozuru imogui; do
  grep -Fx "external-skill=$name revision=$(git -C "$up" rev-parse HEAD)" "$tmp/external-result"
  [[ -L "$CODEX_HOME/skills/$name" && -f "$CODEX_HOME/skills/$name/SKILL.md" ]]
done
if bash "$root/bootstrap.sh" --control-parent-root "$tmp" codex external-skills arbitrary-url; then exit 1; fi
