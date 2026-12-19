# AgentCanon Update Skill

<!--
@dependency-start
contract workflow
responsibility Owns editing, publishing, and consuming AgentCanon as a standalone source repository.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime design
upstream design ../../documents/runtime/bootstrap-runtime.md user lifecycle contract
upstream implementation ../../bootstrap.sh Host lifecycle entrypoint
upstream design ../../README.md native CLI CI and release procedure
downstream design ../../documents/runtime/runtime-log-archive.md eval archive owner
@dependency-end
-->

## Purpose

Use this skill when a task changes AgentCanon source, its shared tool runtime,
bootstrap image, skills, workflow contracts, or the parent-to-AgentCanon update
route. The source deliverable is one reviewed change. When source PR delivery is
selected and authorized, publish it through the existing route. If parent
adoption is also requested, the parent consumes the selected revision through
its own update contract, without vendoring or copying AgentCanon internals.

Issue ownership comes from the current task or its active source Issue.
Keep the lifecycle and release-distribution owners distinct.

## Source checkout and workspace

Edit the AgentCanon repository itself or an existing task checkout. For a
Template or derived parent, the preferred new path is
`<anchor>/workspace/<topic>/agent-canon`. Use standard `git worktree add` for
the same repository and `git clone` for another repository. Do not restore a submodule, vendor checkout, root projection,
source symlink, `notes/`, or AgentCanon test/eval directory in the parent. The
prepared checkout is task-owned. Remove it once no active work needs it and
the selected publication/evidence obligations preserve its state; do not retain
it solely to wait for an unrequested merge or runtime update.

Keep the source checkout clean at the start. Preserve unrelated dirty state;
do not reset, clean, or delete an unknown path. Record the source remote,
current branch, HEAD, and issue/PR identity before editing.

## Source-Free Parent Migration Boundary

A request to remove a parent repository's vendored/live AgentCanon integration
authorizes migration of AgentCanon management edges only. It does not authorize
a parent environment, product runtime, numerical stack, test, permission,
mount, GPU, dependency, or CI semantics refactor merely because those surfaces
refer to AgentCanon.

Before editing, identify the authorized paths, exact AgentCanon management
edges, and mixed-file spans in the current conversation. Edit only those known
surfaces; unresolved ownership is investigated before the affected edit. No
write-set table, migration-status record, or per-path ledger is required.

The source-free migration request covers these evidenced AgentCanon operations:

- remove an AgentCanon gitlink/submodule and its matching `.gitmodules` entry;
- remove AgentCanon-owned root projections, source symlinks, or updater state;
- remove or replace the exact AgentCanon dispatch edge in a mixed parent-owned
  entrypoint, preserving the existing parent command and behavior;
- update parent instructions/docs only to describe the source-free boundary,
  qualified ignored development clone, and external bootstrap route.

`docker/**`, `.devcontainer/**`, product/numerical tests and code,
UID/GID/sudo/`safe.directory`, bind mounts and rootless policy, GPU behavior,
product dependencies/runtime semantics, parent acceptance criteria, and parent
CI beyond the AgentCanon dispatch edge remain parent-owned. A reference to
AgentCanon identifies the span to migrate and the surrounding owner to consult.

When migration requires a parent-owned change, inspect its owner and current
request. Carry an authorized change and its validation into the same task when
it preserves the agreed result. Ask the user about a concrete change to scope,
required behavior, or authority that the current agreement leaves unresolved;
continue independent migration work while that decision is pending.

Validate the AgentCanon management change and any affected parent behavior
through their respective owners. Report the changed paths and the evidence
selected for each claim. Source-side checks establish the migration boundary;
parent behavior is established by its owning validation.

## Runtime bootstrap

Do not install, start, register targets, or update the running environment just
because the source changed. If runtime work is selected and authorized,
use [agent-canon-bootstrap](agent-canon-bootstrap.md#user-flow) for the installed
entrypoint, explicit control root, and the operation the task requires.
Keep project builds and tests in their owning environment.

## Codex and skills

Use that same bootstrap's [Codex launch route](agent-canon-bootstrap.md#command-shape)
when a new session is needed. Global link changes belong to the bootstrap lifecycle.

## Tool route

Every main update, including small documentation or Skill edits, publishes a
verified native release after CI. Follow [Native CLI CI/CD](../../README.md#native-cli-cicd)
and check that source's publication readback. Its deterministic version and
draft-resumption route retain source/artifact identity across retries.

Preserve the existing public Rust command shape. Do not add flat global Python
executables. A catalog entry uses its typed route:

```bash
"$BOOTSTRAP" "${COMMON[@]}" tool run --root <project-root> <catalog-id> -- <args...>
```

The dispatcher validates the typed descriptor, registered target, authenticated
runtime, and requested output capability when the command runs. It rejects
shell command strings and unknown ids. For a caller-selected direct command,
use the explicit argv route:

```bash
"$BOOTSTRAP" "${COMMON[@]}" exec --root <registered-project> -- <existing-command> <args...>
```

Do not infer that every internal Python file is public, and keep Rust
first-class commands on their existing public shape.

## Side-effect and eval rules

Analysis must pass with a read-only source target. A mutation operation must
declare target root, allowed paths, purpose, authority, before/after identity,
and a receipt. Runtime logs, reports, evals, dashboard output, cache, Cargo
target, SQLite, tmp, and `__pycache__` go to the external runtime root.

Runtime, eval, and archive validation must leave the AgentCanon source status
and content unchanged. Compare the source before and after validation; any
source delta is a validation failure. Cleanup removes only transient resources
owned by the current task; persistent shared runtime and install state may
remain in place.

Use the existing eval producers and archive owner. `eval collect` writes a
versioned collection to the runtime spool and records source identity, tool
digest, family status, metrics, and source unchanged. `eval sync` sends the
spool through the typed host Git adapter to
`iwashita-nozomu/agent-canon-log`; it does not implement a second publisher.
Archive branch and retention belong to the log repository. On network/archive
failure, preserve spool and failure receipt for retry. Complete publication
requires non-force push and remote ref/tree/blob readback. Never write eval or
archive state into the AgentCanon source checkout.

## Change route

Resolve the owning Issue, current remote `main`, relevant PRs, and checkout
identity from the task. Reuse or create an Issue-qualified topic branch with
standard Git in the
standalone source checkout; choose worktree or clone from the repository
relationship and use `$agent-update-branch` for lane selection. The parent does
not become the AgentCanon source checkout.

Start at the requested target and governing contract. Follow the
[ROOT_AGENTS target-first boundary](../../ROOT_AGENTS.md#always-on-boundary);
inspect callers only when the selected mechanism or an explicit cross-surface
change depends on them. Do not make a broad use-site survey a prerequisite. For
a source-free parent migration, identify the exact AgentCanon changes and
immutable parent surfaces before editing. Resolve open cross-surface questions
such as command shape, state roots, resource cap, rollback, archive route,
cleanup, or validation before implementation. Keep settled decisions and necessary source context in
the conversation, without a design-status or task ledger.

Implement in the owning AgentCanon clone, keeping affected docs, manifests,
code, tests, and dependency headers aligned. Runtime, cache, eval, and test
outputs stay under the external runtime root, not source-local `.agent-canon`,
`target`, `__pycache__`, or generated-report directories. Do not modify a parent
checkout from this skill. Choose validation from the changed owner and its
execution plane. Preserve failures and unavailable checks as observed; for
runtime/container changes, remove only task-created Docker resources and never
run `docker system prune`.

When source PR delivery is selected, commit only the Issue-owned write set, push
the topic branch, and open or update the AgentCanon PR through `$pr-processing`.
Keep complete scope, validation, cleanup, limitations, and next action in the
record that owns active work. When a PR owns implementation progress, the Issue
needs only its PR link and decision-relevant changes; do not duplicate an
unchanged status. PR delivery does not authorize merge, parent adoption, or
runtime deployment. Source PR merge and consumer adoption are separate decisions.
If either is requested, use its existing owner and verify the selected merged
commit and tree in the intended base. Consumer-owned PR-pin validation
follows [dependency-module-change](dependency-module-change.md); it does not
restore a vendor/submodule route.

Canonical Skill files and their catalog entry are source owners. Do not edit a
generated `.codex/personal/skills/*/SKILL.md` shim directly; use the
[Updating Skills](README.md#updating-skills) and
[skill shim materializer](../../documents/tools/agent-canon.md) routes after
changing canonical source.

## Validation and closeout

For bootstrap/runtime changes, run `git diff --check` in the target checkout
and follow [shared runtime validation](../../CONTAINER_OPERATIONS.md#validation)
for the applicable tests.

Select additional checks from
[Runtime Profiles And Check Matrix](../../documents/runtime/runtime-profiles-and-check-matrix.md).
For documentation-only changes, run the Markdown link/header checks and
`git diff --check`. Test output must name whether the failure belongs to the
AgentCanon tool runtime, host adapter, archive owner, or project execution
environment.

For PR handoff, verify the published source head, changed paths, selected
validation, Issue/PR references, and preservation of unrelated state. Record
missing validation as unverified, not as a passed check or an implicit request
to rebuild the environment. Merge-commit/main readback applies only after an
authorized merge.

Only when the corresponding runtime/lifecycle operation is in scope, verify:

- new bootstrap session uses the explicit control/runtime roots;
- only one owned resident container exists and its limits/readback match;
- source, parent, foreign global Codex entries, and pre-existing Docker
  resources are unchanged; only exact managed global links may change;
- eval collection is in the external spool and archive publication has remote
  readback, or its failure receipt and pending spool are intentionally kept;
- stop/gc/uninstall removed only exact task-owned resources;
- a new Codex session read back isolated skills/agents/hooks/config.

## References

- [Standalone Bootstrap And Shared Tool Runtime](../../documents/runtime/bootstrap-runtime.md)
- [Container Operations](../../CONTAINER_OPERATIONS.md)
- [Runtime Log Archive](../../documents/runtime/runtime-log-archive.md)
- [Source-free parent bootstrap runbook](../../documents/contracts/derived-repo-bootstrap-runbook.md)
