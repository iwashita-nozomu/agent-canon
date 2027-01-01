#!/usr/bin/env bash
# @dependency-start
# contract tool
# responsibility Checks AgentCanon PR readiness for the retained PR-owned checks.
# upstream design ../../../README.md shared automation index
# upstream design ../../../../agents/skills/agent-canon-update.md shared canon PR workflow
# upstream design ../../../../.github/PULL_REQUEST_TEMPLATE.md standalone AgentCanon PR checklist
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_paths.rs validates explicit control/runtime paths
# upstream implementation ../../../runtime/dispatch/agent-canon/src/runtime_boundary.rs owns PR scratch, archive, and receipt output boundaries
# upstream design ../../../../.gitignore repository-local generated artifact exclusions
# @dependency-end

set -euo pipefail

if [[ "$#" -ne 0 ]]; then
  echo "usage: $0" >&2
  exit 2
fi

source "$(dirname "${BASH_SOURCE[0]}")/../common.sh"
# All PR scratch paths belong under the supplied runtime.
unset TMPDIR TEMP TMP XDG_CACHE_HOME PYTHONPYCACHEPREFIX AGENT_CANON_TOOLS_HOME
unset CARGO_HOME CARGO_TARGET_DIR AGENT_CANON_CLI_TARGET_DIR RUSTUP_HOME ELAN_HOME
prepare_ci_runtime AGENT_CANON_PR_BOUNDARY

check_workflows
check_markdown
# Only tracked files can enter the PR; repository ignore rules are the source of truth.
tracked_ignored="$(git ls-files --cached --ignored --exclude-per-directory=.gitignore)"
if [[ -n "$tracked_ignored" ]]; then
  printf 'Tracked files excluded by repository ignore rules:\n%s\n' "$tracked_ignored" >&2
  exit 1
fi

echo "AGENT_CANON_PR_CHECK=pass"
