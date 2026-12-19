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

Use the selected native collaboration ToolCall and existing conversation with
the bounded inputs above. Do not create a custom packet file or run directory.

## Context-preserving continuation

Follow [subagent reuse and parallel work](subagent-bootstrap.md#reuse-and-parallel-work).
Send a compatible active child only changes relevant to its assignment and
authority. An unavailable fixed Luna worker is a blocker, not a reason to swap
models, relabel the task, or claim parent work as child evidence. Preserve the
handoff and continue unaffected authorized work. When independent review is
required, keep it separate from the author and return fixes to the compatible
authorized writer.

## Authority invariants

Luna identity never grants write access. Read-only responsibilities remain read-only. `workspace-write` requires parent-assigned repository-relative paths and no overlap with `do_not_read`. An evidence reference or reuse decision never expands `allowed_paths` or permits a forbidden read. PR creation, merge, close, base integration, and administrative overrides remain parent-owned.

## Profile reuse

Logical roles reuse the configured Luna execution profile. Adding a role does
not create a physical alias or expand team capacity. A list of candidate labels
does not prove that a capability fits the request; use the selected role and
actual gap, with permissions remaining in the explicit authority fields.

## Output

Return the assigned result, supported findings, validation, and observed limits.
Do not report an effective model or effort from the request alone. Without
child-correlated metadata, state “effective runtime unverified.”
