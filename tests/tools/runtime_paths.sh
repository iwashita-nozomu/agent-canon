#!/usr/bin/env bash
# Check the real scan and review entry points in disposable repositories.
set -euo pipefail
source_root=$(cd "$(dirname "$0")/../.." && pwd -P)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
work=$(realpath "$work")
export HOME="$work/home" PATH="$work/bin:$PATH" GIT_CONFIG_NOSYSTEM=1
export AGENT_CANON_NATIVE_BIN="${AGENT_CANON_NATIVE_BIN:-${AGENT_CANON_CLI:-$source_root/tools/bin/agent-canon}}"
unset AGENT_CANON_SOURCE_ROOT AGENT_CANON_PARENT_ROOT AGENT_CANON_ACTIVE_REPOSITORY_ROOT
unset CARGO_HOME CARGO_TARGET_DIR TMPDIR TEMP TMP XDG_CACHE_HOME PYTHONPYCACHEPREFIX
unset AGENT_CANON_TOOLS_HOME AGENT_CANON_CLI_TARGET_DIR
mkdir -p "$HOME" "$work/bin"
for repo in caller source; do
  git init -q -b main "$work/$repo"
  echo tracked > "$work/$repo/input"
  git -C "$work/$repo" add .
  git -C "$work/$repo" -c user.name=Fixture -c user.email=test@example.invalid commit -qm fixture
done
cd "$work/caller"
export AGENT_CANON_CONTROL_PARENT_ROOT="$PWD" AGENT_CANON_RUNTIME_ROOT="$PWD/workspace/run"
mkdir -p "$AGENT_CANON_RUNTIME_ROOT/tmp"
echo keep > "$AGENT_CANON_RUNTIME_ROOT/tmp/existing"

for scanner in gitleaks trufflehog detect-secrets; do
  cat > "$work/bin/$scanner" <<'SH'
#!/usr/bin/env bash
set -eu
[[ $TMPDIR == "$AGENT_CANON_RUNTIME_ROOT/tmp" && $CARGO_HOME == "$AGENT_CANON_RUNTIME_ROOT/cache/cargo-home" ]]
touch "$AGENT_CANON_RUNTIME_ROOT/${0##*/}"
echo '{"results":{}}'
SH
  chmod +x "$work/bin/$scanner"
done
bash "$source_root/tools/validation/ci/checks/scan_secrets.sh" --root "$work/source" --current-only
for scanner in gitleaks trufflehog detect-secrets; do
  [[ -f "$AGENT_CANON_RUNTIME_ROOT/$scanner" ]]
done
[[ $(< "$AGENT_CANON_RUNTIME_ROOT/tmp/existing") == keep ]]
[[ $(ls -A "$AGENT_CANON_RUNTIME_ROOT/tmp") == existing ]]
[[ ! -e .agent-canon && ! -e "$work/source/.agent-canon" ]]

ci=tools/validation/ci
mkdir -p "$ci/runners" "$ci/checks"
cp "$source_root/$ci/runners/pre_review.sh" "$ci/runners/"
cp "$source_root/$ci/common.sh" "$ci/"
cat > "$ci/checks/run_python_quality_checks.sh" <<'SH'
[[ "$TMPDIR" == "$AGENT_CANON_RUNTIME_ROOT/tmp" ]]
SH
export AGENT_REPORT_DIR="$work/review/reports" AGENT_CANON_RUNTIME_ROOT="$work/review"
bash "$ci/runners/pre_review.sh"
grep -Fxq 'status=passed' "$AGENT_REPORT_DIR/verification.txt"
[[ ! -e reports ]]
