# Agent Update Branch Skill
<!--
@dependency-start
contract skill
responsibility Documents Agent Update Branch Skill for this repository.
upstream design ../canonical/CODEX_WORKFLOW.md provides branch and closeout policy
upstream design ../../documents/operations/BRANCH_SCOPE.md commit/push authority and local-only state
upstream design ./agent-canon-update.md owns standalone AgentCanon source PRs
@dependency-end
-->

Use this skill when agent-runtime updates should not be mixed into ordinary feature work.

## Branch Reuse

Reuse the current branch / PR when it owns the same selected update and its scope
remains compatible. Create an `agent-updates/*` branch only when the selected
source or private-record update needs its own checkout. Use standard Git and the
repository's checkout owner to choose a worktree or clone and an Issue-qualified
branch name. The task's selected operation supplies its scope; no extra
`branch_creation_reason` record or command-segment approval is required.
Preserve existing checkout state. Force, overwrite, or deletion operations still
follow the owning Git contract for destructive changes.

## Lanes

- `knowledge-eval`: private knowledge/feedback, eval manifests, eval results,
  and local skill prompt feedback only. These records do not update shared source.
- shared source: only selected, reusable improvements intended for AgentCanon's
  canonical skills or tools go through `$agent-canon-update`. Parent adoption is
  a separate consumer operation under its own dependency contract.
- `integration`: combines selected source branches into a local base; local merge
  ordering, conflict preservation, and integrated-head readback belong to `$integration`.

The parent repository never becomes an AgentCanon update hub and no source pin
or projection is maintained. Standard Git owns checkout creation, reuse, merge,
and removal; this skill owns lane selection only.

## Knowledge-Eval Lane

Change only `eval/` source contracts, `.codex/personal/skills/*/SKILL.md`, or
run-local evaluation inputs that document private feedback. Producers,
checkers, and static fixtures remain under `eval/`; generated reports and
packets go to the explicit external runtime spool and are published through
the `agent-canon-log` archive.

Identify a private knowledge/eval-only update in the commit message. Use standard
`git push` when the task authorizes publication to the designated remote.

## AgentCanon Source Updates

Use the standalone AgentCanon development checkout prepared with standard Git
and keep the parent
tracked tree unchanged. `$agent-canon-update` owns the source Issue, source
PR, runtime validation, and `main` readback; do not duplicate that route here.

## Integration Handoff

When selected source branches must be combined locally, hand the branch set and
dependency order to `$integration`. That skill owns local merge/conflict
resolution and integrated-head readback. Push/share, GitHub PR publication, and
remote PR merge are separate selected operations owned by `$pr-processing`.
This skill does not repeat integration commands or merge gates.

## Validation

Review the selected lane's changed paths with `git diff --name-status <base>...HEAD`.
Include staged and unstaged changes when reviewing work before a commit.
