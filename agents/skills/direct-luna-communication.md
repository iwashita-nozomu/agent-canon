# Direct Luna Communication
<!--
@dependency-start
contract skill
responsibility Owns bounded packet exchange and truthful handback for direct Luna subagents.
upstream design ./agent-orchestration.md selects the logical role, Skill set, execution profile, and authority.
upstream design ./subagent-bootstrap.md owns launch readiness and lifecycle handoff.
upstream design ../canonical/CODEX_SUBAGENTS.md owns capacity and logical-role lifecycle policy.
downstream implementation ../../tests/tools/test_direct_luna_topology.py validates profile-level topology.
@dependency-end
-->

## Purpose

Exchange one bounded packet between the parent and a directly selected Luna subagent without sharing implicit raw history or creating a physical custom-agent alias per logical role.

This Skill owns packet construction and handback semantics. The handoff records the requested model and effort; they do not prove the child's effective runtime. This Skill does not choose the logical role, replace specialist Skills, grant authority, or provide a fallback model.

The handoff's `authority` defines assigned work scope. Effective permissions
are inherited from the parent session and enforced by the selected runtime;
this profile classification does not prove a particular permission setting.

## Inputs

The parent supplies `logical_role_id`, one or more existing `skill_ids`, `reasoning_effort`, `authority`, bounded `allowed_paths` and `do_not_read`, `expected_output`, the parent-owned `validation_route`, bounded `objective` and `context`, and applicable `request_clause_ids`.

Use the existing `context` to carry the relevant source, design, or Issue references and the actual reuse decision: which existing capability fits, what gap remains, and why the selected change is necessary. Worker and reviewer use the same evidence. Do not transcribe it into a second `reuse_survey` schema or require a fixed disposition vocabulary, non-empty `test_paths`, every historical evidence dimension, or a `not_applicable` token.

A bounded edit needs the evidence relevant to that edit, not an exhaustive asset inventory. A real missing design or reuse decision is resolved with its owning source; a non-empty field alone is not proof that investigation happened. References are context, never read or write authorization.

## Procedure

When a direct Luna child is selected, reuse the current request, source context,
and actual reuse decision. Investigate history or prior design only when a split,
extraction, or suspected missing predecessor makes it relevant. Keep the selected
capability and remaining gap in the existing context rather than building a
second inventory.

Use the selected native collaboration ToolCall. Put the objective, relevant source
context, authority and bounded paths, expected output, and validation route in
the message. Reuse the current conversation; do not create a custom packet file
or run directory. The requested model and effort are not runtime readback. When
child-correlated metadata is unavailable, report effective runtime unverified.

Use the handoff.s expected output, findings, observed limitations, and validation
observations as the handback. State whether effective runtime is unverified
when no child-correlated readback exists. Continue with a compatible active
child by sending only the changed objective, findings, or scope within its
authority. A new child is for
initial work, a child that actually ended or was lost, or independent review;
unverified native resume is not a continuation route.

## Context-preserving continuation

Reuse a compatible active worker through implementation and repair. Stage changes,
packet names, or prompt shortening do not justify closing it and reloading context.
Use existing source/design references and send only the relevant delta.

An unavailable fixed worker is a blocker, not a reason to spawn a read-only Luna
reviewer and then a new Luna writer, even with explicit identical model selection.
Preserve the candidate and handoff context, report the blocked scope, and continue unaffected
authorized work without silently substituting models or claiming parent results as child evidence.

Start a fresh child only for an already selected responsibility that cannot reuse
an existing compatible child: initial work, an actually ended/lost child, or required
independent review. An unchanged authorization, model, or runtime blocker is not
cleared by a new role or packet. When review is independently required, keep it
separate from the author and reuse the reviewer for focused rechecks; return fixes
to the same active authorized writer, not a newly spawned writer by default.

## Authority invariants

Luna identity never grants write access. Read-only responsibilities remain read-only. `workspace-write` requires parent-assigned repository-relative paths and no overlap with `do_not_read`. An evidence reference or reuse decision never expands `allowed_paths` or permits a forbidden read. PR creation, merge, close, base integration, and administrative overrides remain parent-owned.

## Profile reuse

Logical roles reuse the configured Luna execution profile. Adding a role does
not create a physical alias or expand team capacity. A list of candidate labels
does not prove that a capability fits the request; use the selected role and
actual gap, with permissions remaining in the explicit authority fields.

Model identity does not preserve context: fresh reviewer and writer instances each
reconstruct their needed context, while compatible continuation reuses it and needs
only the delta. This is the engineering basis, not a measured token-saving claim.

## Output

Return the expected child output and observed limitations. Do not report
effective runtime identity unless child-correlated evidence is available; when
it is not, state “effective runtime unverified.”
