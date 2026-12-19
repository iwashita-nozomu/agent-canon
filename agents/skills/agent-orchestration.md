# agent-orchestration

<!--
@dependency-start
contract skill
responsibility Selects workflow, Skill, role, and execution routes for repository work.
upstream design ../canonical/CODEX_ROUTING.md task and workflow selection
upstream design ../task_catalog.yaml typed workflow and execution route
upstream design ./catalog.yaml public Skill identity and discovery
upstream design ./skill-dependencies.yaml Skill prerequisites and ordering
upstream design ../COMMUNICATION_PROTOCOL.md collaboration capability and handoff boundary
upstream design ../../references/skill-tool-coordination.md existing and external capability assessment
upstream design README.md task skill composition and external Skill installation route
downstream design ../canonical/CODEX_INTAKE.md owner-first read route
downstream design ../canonical/CODEX_COMPLETION.md validation and closeout
downstream design ./codex-task-workflow.md repository execution
downstream design ./pr-processing.md dependent PR queues
@dependency-end
-->

## Purpose

Select the next owner and execution route from the request and current context.
Use at intake or when new evidence changes that choice.

## Decision Order

Keep the request-wide outcome as the routing anchor. Match the required result
and guarantees to an existing route before splitting the work into cases; split
only when a difference changes the owner, required guarantee, or conclusion.
Check premises that could change that choice against the governing sources.
Treat unresolved premises as provisional. Revisit the relevant premises and
route when evidence conflicts with them or leaves the expected result
unverified.

Ask before changing agreed scope, result, required properties, or major approach.
Give the checked facts and the decision's effect. Continue independent authorized work.

Select the Skill from the requested task and use the existing tool that can
answer the open question. For an unresolved read-only route, use
[`route --prompt`](../../documents/tools/route.md) and check its candidates
against the request before use. Activate specialists for a decision or
guarantee they own.
Route mathematical work to
[computational-optimization](computational-optimization.md) for
[loss definitions and term changes](computational-optimization.md#loss-changes)
and [hyperparameter selection](computational-optimization.md#hyperparameter-selection),
including learning-rate choices and diagnosis of poor training settings.

## Delegation selection

Prefer the current agent under [ROOT](../../ROOT_AGENTS.md#task-entry). Delegate
for an explicit request, needed independent judgment, or useful separable work;
weigh context transfer and integration against the benefit. Keep sequential work
and compatible continuation together. Publication or resumption alone needs no
child; available slots and role inventories do not require filling them.

## Owner-First Read Trace

Use the registered path for the selected Skill. Resolve its links relative to
that file. Read the target and the relevant section together when independent.
Reuse this evidence across implementation and review. Follow a new reference
when an assumption, a conflicting result, or a changed file requires it.

## Skill and tool cooperation

Use existing tools at their actual target and judge results against the request.
Follow pending operations to their result. On failure, check the input and the
owning boundary, then resume the requested operation by a supported route.
Use [reuse feasibility](../../documents/conventions/software-engineering-principles.md#reuse-feasibility-support)
when the choice of an existing capability matters.

## Reusing a resolved tool decision

Reuse a resolved decision only when the selected runtime has an explicit
mechanism for it and the recorded action, literal arguments, target revision,
permission scope, causal inputs, and successful receipt still match. Execute
the saved action through the canonical tool interface. A new semantic choice,
changed input or authorization, unsupported evidence, partial failure, or
selector abstention returns to the ordinary decision path. Prior approval does
not authorize a new target or operation.

For example, a repeat read may reuse a result only for the same immutable
resource revision and access scope. A changed revision or scope requires a new
read. Compare a selected change on complete tasks with the existing evaluation
owner: preserve output quality and side effects while measuring model calls,
tool calls, and tokens that the runtime actually records. Missing telemetry is
unmeasured, and a paper's reported savings are not an expected result here.
See the [HarnessMM paper](https://arxiv.org/abs/2610.32813v1) for the source
mechanism; its benchmark measurements are not AgentCanon targets.

An isolated synthetic report fixture made the guard behavior concrete. After the
`api-check` callback was interrupted before returning a successful receipt, the
baseline re-called `source-read` on resume and `schema-check` on resume and
when its completion was replayed. The guarded path reused only successful
receipts for the same action, arguments, target revision, permission scope, and
causal inputs;
it retried the incomplete `api-check`. Both paths produced the same final report
and passed the independent acceptance check. In that fixture, callback attempts
for source/schema/API checks were `2/3/2` for baseline and `1/1/2` with reuse.
Changing revision, permission scope, causal input, arguments, or receipt success
status called the owner callback instead of reusing the old result. These counts
characterize the synthetic fixture only; they are not AgentCanon runtime
telemetry or a product efficiency result.

## Sequential work and parallel work

Order a step after the output it consumes; parallelize only steps that have no
dependency or competing write. For example, generate an artifact before a
check that reads it, while independent checks on separate existing files may
run in parallel. If one parallel check fails, retain successful results and
retry only the failed work. A repeated completion notification does not rerun a
successful side effect or prove acceptance: inspect the actual result against
the request. Keep an independent review when the request or owner requires it;
do not fold every delegated step into one loop. This example applies the
[workflow article](https://towardsdatascience.com/graph-engineering-for-ai-agents-from-prompts-and-loops-to-workflows/);
it does not assert a speedup.

A report acceptance flow illustrates the dependency boundary: read the selected
source first, then run schema and API-result checks that do not depend on each
other; assemble the final report only after both artifacts exist, then let the
independent review read that report. In an isolated interruption fixture, a
completed schema artifact survived while the API callback was interrupted. A
resume reused that successful result, retried the incomplete callback, and wrote
the same final artifact as the direct baseline. Replaying schema completion did
not run the guarded callback again. A separate child-start/exit-0 control with no
final artifact failed the independent acceptance check. This fixture shows the
resume and acceptance conditions; it does not measure workflow speed or imply
that all tasks should be folded into one loop.

## Optional Spec Kit feature route

Use Spec Kit only when the user or selected workflow chooses its feature path.
Its official CLI initializes the project; the generated agent skills perform
the process steps in chat. The inspected release is `specify-cli` `1.5.1`
(commit [`76b80b5f439b7413978c2b28c752a09f92918b3e`](https://github.com/github/spec-kit/commit/76b80b5f439b7413978c2b28c752a09f92918b3e)).
Install from that exact revision through the official CLI path, then initialize
a new project with the Codex integration:

```bash
uv tool install specify-cli --from git+https://github.com/github/spec-kit.git@76b80b5f439b7413978c2b28c752a09f92918b3e
specify init <project> --integration codex --non-interactive --script sh
```

For an existing project, follow the official
[adoption guide](https://github.github.io/spec-kit/how-to/existing-projects.html)
and review the pre-initialization baseline; its `--force` option may replace
files at conflicting managed paths. After the existing work is committed or
stashed and the target integration is selected, the upstream existing-project
command is `specify init --here --force --integration codex`. Do not initialize
all repositories as a precondition for ordinary work. Invoke the process skills separately in Codex
as `$speckit-specify`, `$speckit-clarify`, `$speckit-plan`, `$speckit-tasks`,
`$speckit-analyze`, `$speckit-implement`, and `$speckit-converge`; these are
agent skills, not terminal commands. Constitution, checklist, clarification,
and analysis steps are selected only when the feature needs them.

The active feature comes from `.specify/feature.json` or the
`SPECIFY_FEATURE_DIRECTORY` override, not from the Git branch. Before every
mutating skill, compare that active path with the selected feature directory.
On one branch, test feature A active while feature B is requested, then switch
to B and verify the next output is under B before invoking another mutating
skill. The project `.specify/.gitignore` excludes the feature pointer, so branch
checkout does not reset it. `SPECIFY_FEATURE_DIRECTORY` takes precedence over
the pointer, and core scripts may persist the override back to it. For parallel
contexts in one checkout, `SPECIFY_FEATURE_NO_PERSIST=1` prevents that pointer
write; it does not change the selected target. Clear stale environment overrides
and verify the output path before each write. Clarification
answers go back into the specification; analyze is read-only; contradictions
are resolved in the source artifacts. Reuse `spec.md`, `plan.md`, and
`tasks.md` as feature references in the existing request/design/implementation
owners; do not copy them into a second ledger. After implementation,
convergence-added tasks return to the implementation owner. A convergence
report, checklist marker, or successful command exit is not acceptance evidence;
check the actual behavior with the existing independent oracle.

The [official installation guide](https://github.github.io/spec-kit/quickstart.html),
[Codex integration guide](https://github.github.io/spec-kit/integrations/codex.html),
[feature environment variables](https://github.com/github/spec-kit/blob/76b80b5f439b7413978c2b28c752a09f92918b3e/docs/env-vars.md),
and [Agentic SDD reference](https://github.github.io/spec-kit/reference/agentic-sdd.html)
describe this pinned route. This adapter uses those commands and generated
artifacts; it does not add another SDD engine.

## Local Capability Priority

Reuse known local/host ownership and the [task skill set](README.md#task-skill-sets).
Direct-peer communication needs observed runtime capability; otherwise use parent
relay or a durable artifact. The [communication protocol](../COMMUNICATION_PROTOCOL.md)
owns that selected handoff. Return provider results to the content owner.

## Write-Capable Handoff Validation Trust Boundary

Run assigned commands and mechanism-required static/read-only checks. Do not add
default suites or restart running checks. Return unexpected routes to the owner;
unavailable required verification stays unverified.

## Decision Sufficiency Packet

Resolve only questions that could change outcome, mechanism, or validation using
current owner evidence. Carry decisions in the conversation or native handoff.
No separate work ledger is needed for coordination or resumption.

## Review Activation And Adjudication

Choose one owning review for the responsibility. Add a specialist for a distinct
claim that owner cannot judge. Verify findings against current contracts,
reachable effects, and a witness or sound static evidence before repair.

## Outputs

When routing is requested, return the selected owner/route, required validation,
and unresolved decisions. Otherwise apply the route and report facts affecting
progress through the existing task update or handoff.
