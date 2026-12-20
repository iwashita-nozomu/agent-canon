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
grep -Fq lean_skill_source_modified "$tmp/error"
grep -Fx 'local edit' "$CODEX_HOME/skills/lean-proof/SKILL.md"
export CODEX_HOME=$tmp/separate
mkdir -p "$CODEX_HOME/skills/lean-proof"
printf 'local owner' > "$CODEX_HOME/skills/lean-proof/SKILL.md"
if install > "$tmp/output" 2> "$tmp/error"; then exit 1; fi
grep -Fq lean_skill_collision "$tmp/error"
[[ "$(cat "$CODEX_HOME/skills/lean-proof/SKILL.md")" == 'local owner' ]]
[[ ! -e "$tmp/.runtime" ]]
