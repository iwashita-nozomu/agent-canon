# agent-learning

<!--
@dependency-start
contract skill
responsibility Routes private knowledge and feedback to the external log owner and applies selected behavior-learning decisions.
upstream design ../../documents/runtime/private-feedback-knowledge.md private log command and storage contract
upstream design ../../documents/operations/notes-lifecycle.md public failed verification and topic reuse
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs native private knowledge and feedback commands
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/behavior_event_assembly.rs runtime behavior evidence
@dependency-end
-->

## Reader Map

Choose the record's owner before reading an operating procedure. The public
catalog's private-knowledge/feedback and behavior-learning description is the
activation boundary for this Skill.

| Current need | Read next |
| --- | --- |
| Record or reuse a public repository-specific verification failure | [Notes Lifecycle](../../documents/operations/notes-lifecycle.md#failed-verification-record), or [Retrieve Before Deciding](../../documents/operations/notes-lifecycle.md#retrieve-before-deciding); return to the current task |
| Search, record, read back, or synchronize private knowledge / feedback | [Operating Route](#operating-route) |
| Feedback requires a decision about agent behavior, active Skills, or recurrence | [Mandatory Behavior and Learning Contract](#mandatory-behavior-and-learning-contract), then the selected record operation |
| Finish the selected recording or learning operation | [Closeout Decision](#closeout-decision) |

Saving a public failure memo does not activate private capture, calibration, or
behavior evaluation. A private knowledge lookup does not require a behavior-eval
run. When one task genuinely needs both, preserve their distinct results and
reuse existing records rather than capturing the same observation twice.

## Purpose

Keep independent private problem-solving knowledge and feedback in authorized
`agent-canon-log` topics. Stable rules belong to their canonical owner; private
knowledge is neither a second public canon nor raw chat copied into the source tree.
Public failed verification remains with the existing topic-note owner above.

## Use When

Use when private knowledge/feedback curation, an explicit private recording request,
or evidence-backed agent behavior learning is active. Relevant causes include a
routing miss, weak Skill invocation, reviewer feedback, or a task retrospective
that changes a future execution decision. Public topic recording alone follows
Notes Lifecycle directly.

## Core References

- [Private log contract](../../documents/runtime/private-feedback-knowledge.md)
- [Notes Lifecycle](../../documents/operations/notes-lifecycle.md)
- `tools/runtime/dispatch/agent-canon/src/private_feedback.rs`
- `tools/runtime/dispatch/agent-canon/src/behavior_event_assembly.rs`
- `eval/definitions/agent_behavior_eval.toml`

## Mandatory Behavior and Learning Contract

Read this section when behavior feedback requires calibration or evaluation.
Separate stable user preferences from observations; record source, evidence,
scope, confidence, and the decision rather than a raw transcript. Stable preferences
are explicit changes to the relevant AGENTS or canonical owner, not private canon.

Use existing hook logs and selected evaluation results as behavior evidence.
Skill invocation, subagent routing/lifecycle, tool gates, prompt evaluation,
review feedback, and diff-check decisions retain their event owner. Select the
affected Skill, prompt, workflow, evaluation, or knowledge owner from the evidence.
The active Skill set is the first calibration candidate for an observed Skill gap;
record the repair and its validation, or the evidence supporting unchanged behavior.
A single observation normally becomes scoped guidance or an example; a hard rule
requires a repeated observation or a checker-backed invariant.

Use the evaluation owner and `agent_behavior_eval.toml` only for a selected behavior
evaluation or a changed behavior contract that requires it. Preserve feedback action,
calibration decision, selected validation, and unresolved handoff in the existing
task record. Do not duplicate event fields, require a new decision token, or run
all behavior evaluations to save an ordinary knowledge topic.

### Raw and derived evidence comparison

When comparing raw history retrieval with derived knowledge, use the same
authorized or synthetic corpus and the same frozen questions on both paths.
Include a latest-correction question, a time-qualified question, a question that
needs relations across multiple records, and a different-scope control. Keep
the expected answer and the source locations independent of either search
result. Evaluate both answer correctness and whether the retrieved evidence
contains the necessary value, correction, time, or relation.

Classify each miss at the observed boundary: retrieval did not return the needed
source; the source was returned but interpreted incorrectly; or derivation
discarded information that the raw record retains. Keep those outcomes separate
from an unavailable raw-byte route. The current private-log owner does not
publish raw payloads as ordinary Git files, and missing remote bytes are not
searchable evidence. Do not send private corpora to an external embedder under
this comparison. If the selected route cannot read both representations, report
the comparison as unmeasured instead of substituting a different retriever or
inferring that either representation is better. The cited Raw-RAG paper is a
benchmark result for its evaluated conversation tasks, not a general memory
quality guarantee ([paper](https://arxiv.org/abs/2610.30755v1)).

## Operating Route

Use this section for authorized private knowledge/feedback operations. Commands are
logical commands carried through the current context's
[existing execution route](../canonical/CLI_ENTRYPOINTS.md#tool-commands).

1. Identify the purpose/candidate, source revision, relevant conditions, expected
   and observed result, reproducible command or inspection, evidence locator,
   verified conclusion, and reuse/recheck conditions. Keep established cause distinct
   from a failure observation. Resolve a cause needed for the current decision through
   the owning investigation and add the result to the same topic.
2. Before adopting or rejecting a candidate, use `agent-canon k search --query
   <topic>` and `k read <topic>` for relevant existing private knowledge. Search
   matches record locators, not body text; its `storage` field distinguishes
   pending spool records from archived records, including duplicate locators.
   When locator search cannot identify a content-only match, select the local
   full-text backend explicitly with `k search --content --query <text>`; use
   `--history` only when searching superseded or removed records. Content search
   returns locators and digests without snippets. Read a returned locator with
   `k read <locator>` and add `--show` only when its body is needed. Neither
   search nor read records that the knowledge was used.
   For a selected raw-vs-derived memory comparison, run
   `k search --compare --query <text>` on the same snapshot and compare its
   `raw_evidence` and `derived_pages` partitions. Check every returned locator's
   storage state and scope before reading it; the comparison reports retrieval
   and cost/latency evidence, not answer quality or automatic scope filtering.
   Compare inputs, revisions, configuration, and guarantees. Reuse results under
   unchanged premises; verify changed decision-relevant premises. Search failure
   or an unperformed search is not evidence that no topic exists.
   For cross-source derived pages, inspect `k wiki lint [<page>]` and use
   `k wiki read <page>`; a stale page is excluded from current content search.
   Select its exact immutable revision with `--revision` or `--as-of` when an
   earlier synthesis matters.
3. Choose one existing capture. Independent feedback uses `agent-canon f add <topic>
   --stdin`; reusable knowledge uses `agent-canon k add <topic> --stdin`. Use the
   behavior owner's runtime-feedback operation for its structured events, without
   duplicating the same observation into runtime-feedback, f, and k. Preserve
   the existing verification when recording later correction or
   counterevidence: knowledge candidate locators are immutable, and different
   content at an occupied locator fails with `content_conflict`. Use a new
   content-addressed feedback record or a new knowledge topic linked to the
   prior locator.
   For a concept or comparison synthesized from multiple sources, use
   `k wiki revise <page> --allow-source <locator>=sha256:<digest> --stdin` and
   repeat `--allow-source` for each selected source. Each claim must use a
   locator and digest from that allowlist and an exact source span. Updates to
   an existing page require its current
   `--base-revision`; this preserves concurrent and user edits. Mark a correction
   with `--supersedes` or a withdrawal with `--retracts` when adding its private
   source record, then run `k wiki lint` and revise only pages the lint reports
   stale. Citation checks validate source identity and span presence, not logical
   entailment, so review the relation between each claim and its cited text.
   After a task actually applies private knowledge, record that use with
   `agent-canon k use <topic>` under the task or run scope. Lookup or readback
   alone is not use evidence. A private Skill candidate requires the same
   candidate digest to be applied in two distinct task/run scopes; repeated use
   in one scope or a different digest does not qualify.
4. Read back the saved record and use receipt with `k/f status`, targeted
   `k read`, and the `k use` receipt as applicable. A spool write is not remote
   publication. When synchronization is needed, execute existing `k/f sync` and
   verify that operation's result; a healthy global status or another record's
   success does not prove this record arrived.
5. An authorized stable-rule promotion updates the existing canonical owner and
   reads back that change. It does not copy permanent policy into private knowledge
   or automatically publish private text.

Keep the original receipt/record identities and the owner's retention/retry rules.
Private content stays outside public Issues, PRs, dashboards, source files, and
handoffs; use an authorized locator and a publishable finding instead.

## Evidence Boundary

| Evidence | Owner |
| --- | --- |
| Raw runtime event, transcript, chronology | runtime archive / evidence owner |
| Actionable repository defect | repository-qualified GitHub Issue |
| Public failed verification and reproduction | `documents/notes/failures/` topic record |
| Reusable private knowledge or feedback | authorized private `agent-canon-log` topic |
| Permanent shared rule | owning canonical document / AGENTS |

## Closeout Decision

Report the operation, evidence, conclusion, and reuse conditions. Reuse the
targeted readback for an unchanged record; verify changed revisions or unverified
remote results when in scope. Distinguish saved, synchronized, and verified remote
states. `no_op` needs evidence of no change; a write failure is not a no-op.

For the selected behavior-learning branch, also resolve or explicitly hand off the
feedback action (`prompt_repair`, `eval_update`, `knowledge_record`, or `no_op`),
calibration decision, and any selected behavior-eval result. Other branches finish
with their record/search result and do not inherit this evaluation obligation.

An unavailable entrypoint or a failed search/write/sync/readback is recorded with the
actual attempted operation, observed result, unperformed scope, and next owner/action.
Keep saved spool with its owner. Do not claim unsaved content is saved or put private
text in public source as a fallback. Unrelated runtime repairs, a new conversation,
or a whole evaluation rerun are not prerequisites for independent recording work.
