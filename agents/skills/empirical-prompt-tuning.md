# empirical-prompt-tuning
<!--
@dependency-start
contract skill
responsibility Improves reusable agent instructions through fresh empirical evaluation and fixed-point iteration.
upstream design ./README.md shared public skill canon
upstream implementation ./catalog.yaml public skill identity, discovery, and commands
upstream implementation ./skill-dependencies.yaml prerequisites and routing relations
upstream design ../../documents/design/responsibility-rationale.md evidence-based instruction revision
upstream design ./research-workflow.md selection and final evaluation boundary
upstream design ../../documents/design/opst-implementation.md OPST curriculum/training boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs generated runtime discovery shim
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_alignment.rs skill readback
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/opst.rs optional OPST scenario projection
@dependency-end
-->

## Purpose

Improve reusable instructions from observed outcomes. Use this route when the
user requests evaluation or a change depends on an unresolved behavior question.

## Workflow

Start with the ordinary request and the decision, action, or result the
instruction should change. For a collection, use the existing catalog and rule
owners to cover the requested scope. Reuse a case across owners when each
relevant outcome is observable. Keep activation and execution distinct.

Freeze representative inputs, success criteria, and material regressions before
running a comparison. Keep the model, tools, inputs, and conditions comparable.
If evaluating discovery, use requests that omit the skill name. If evaluating
the skill's added value, include a control without it. Use an unused final
evaluation set for claims about unseen tasks. See
[Selection and Final Evaluation](research-workflow.md#selection-and-final-evaluation).

For writing or generation Skills, compare the actual outputs produced for the
same source material and requested scope. Have an independent evaluator cite
artifact locations when judging claim accuracy and support, preservation of
provided information, observation versus interpretation, material limitations,
fit to the language / field / venue, and changes beyond the request. Keep the
criteria separate from the writer's prompt. Static checks establish source
consistency, not improved writing quality; word, heading, or token counts are
not quality oracles.

Use the existing evaluation route and the needed runtime surfaces. The
`skill_evaluator` handles one scenario in a fresh, read-only, artifact-only
session. Give it the task and its dependencies, keeping the expected answer
independent. Label unavailable resources, artifact-only judgments, and observed
execution separately.

Read the output and, when available, the actions that produced it. Locate a
supported defect in discovery, instructions, tool handoff, or the underlying
execution path. Revise the responsible owners together and compare the resulting
workflow, including repeated reading, gates, and downstream work. Retain the
instructions that change decisions and preserve the agreed outcome, authority,
and safety. Keep the existing version when the candidate regresses or the
evidence leaves the decision open.

Before retaining a behavior edit, use the evidence-backed scope/action gate:
localize the failure and inspect its run and revision references; choose
no-change when the evidence is insufficient or the event is an isolated
execution slip; map a recurring failure to its responsible controller, base
prompt, specialization, or skill; and check the actual write target, changed
region, preserved authority clauses, candidate digest, and regressions. For
claims about unseen tasks, retain the independent final evaluation set and
record which runs informed selection. For a known regression, keep the fixed
case and independent success criteria without adding a training or holdout
stage. Evaluate inherited roles before changing a base prompt. Try a skill before adding an agent for a
missing capability, and repartition only incomplete steps after overflow while
preserving completed artifacts. Repeated revisions at one level return the
decision to diagnosis. Keep measured success, regressions, run counts, token and
cost totals, and memory use separate; keep counters unknown when the run did not
measure them.

The opt-in `run-evaluation --scenario-fixtures` route checks this contract on
synthetic fixtures through the existing scenario runner and Markdown Eval
report. Its size and retention limits are fixture policy, not settings copied
from [EMMA](https://arxiv.org/html/2610.35966v1) or universal runtime defaults.
Fixture approval does not adopt a live candidate: use the retained-version
workflow above with a fresh independent evaluation and keep inference memory
frozen.

Recheck the failed case and neighboring cases whose guarantees could change.
Continue while another run can resolve the adoption decision. Report evidence
from comparable runs for behavior changes and use static checks for source
consistency. See the
[revision rationale](../../documents/design/responsibility-rationale.md#evidence-based-instruction-revision).

## Optional OPST curriculum

When an explicitly selected task uses On-Policy Self-Training, the
`agent_canon::opst::run_curriculum_round` API keeps generation, fresh-context
answer recovery, paraphrase verification, and student difficulty rollouts as
separate backend calls. Use a task-owned answer comparator. The resulting
`skill_evaluation_scenarios` contain the accepted question and scenario ID only;
use them as seeds for the existing frozen, answer-free Scenario Packet route.
Keep candidate answers, rationales, oracle outcomes, and training state outside
the evaluator's allowlist.

Curriculum selection does not revise the Skill and does not train model weights.
The separate `agent-canon opst train` route consumes selected curriculum rounds
and trains the bounded CPU reference model described in
[OPST implementation boundary](../../documents/design/opst-implementation.md).
Do not describe this fixture as a pretrained LLM adapter, benchmark result, or
effective self-improvement. A live model backend must be selected and verified
before using it for that claim.

## Scenario Packet

Use the existing task or evaluation artifact for the instruction, scenario,
dependencies, independent criteria, and runtime context. For `skill_evaluator`,
follow the Scenario Packet in the task catalog and
[Codex Subagents](../canonical/CODEX_SUBAGENTS.md).

## Candidate instruction iteration

Keep the retained instruction and the proposed instruction as separate
revisions for each comparison. Use existing commit and run identities to name
the exact source evaluated; the candidate being generated does not establish
that a later evaluator or host actually read it. If the source bytes used by a
run cannot be identified, treat application of that candidate as unconfirmed.

The evaluator supplies observations to the parent, which owns adoption,
rejection, or stopping. A proposer may rewrite the candidate from the judge's
failure notes, but does not grade it or publish it. A rejected candidate or a
stopped loop leaves the retained revision in use. After acceptance, confirm in
the next host run that the selected candidate revision was read before marking
it applied. Use the existing evaluation and closeout artifacts; do not add a
second registry, approval service, or automatic tuning loop.
The [Table for N example](https://github.com/cuppibla/table-for-n/blob/main/loop/flywheel.py)
separates host, judge, router, and proposer responsibilities and sends a
candidate to the next host run; reuse that state distinction without adopting
its ADK implementation or fixed stopping rules.

## Phase diagnosis and recurrence

For a selected prompt evaluation, start with the existing Iteration 0 check:
compare the instruction's activation description with its actual body and
current callers. If the behavior still fails, use observed input and output to
locate the relevant phase: Understanding, Planning, Execution, or Formatting.
Diagnose only phases supported by evidence; do not add a dispatch or rewrite
all phases by default.

Before repeating an earlier repair, search the existing knowledge owner for
that failure and compare its revision, conditions, and result with the current
case. If the same failure returned, record why the previous fix did not prevent
it and revise the owning rule or its activation boundary. Keep the issue, cause,
and reusable repair rationale in the current evaluation record or existing
knowledge topic; the source's Issue/Cause/General Fix Rule labels are useful
content distinctions, not a second report schema. Do not impose fixed
thresholds or claim improvement without the existing fresh-evaluator evidence.
This phase-local diagnosis follows the procedure in
[mizchi's source Skill](https://github.com/mizchi/skills/blob/f8457b0/skills/empirical-prompt-tuning/SKILL-ja.md),
while keeping AgentCanon's current report and adoption owners.

## Reporting

Record the versions compared, observed outcomes and limits, and the adoption
decision with its reason. Record tool calls or token use when the runtime
supplies them and they affect the decision. Treat variation between runs of
identical instructions as variation in execution.

For compact authoring and comparisons with the skill enabled and disabled,
see the [OpenAI skill guidance](https://developers.openai.com/plugins/build/skills)
and [Anthropic skill-creator](https://github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md).
