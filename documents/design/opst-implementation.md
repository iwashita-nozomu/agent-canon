<!--
@dependency-start
contract design
responsibility Defines the AgentCanon OPST curriculum and CPU training boundary.
upstream design ./README.md design document index
upstream design ../../agents/skills/empirical-prompt-tuning.md existing instruction-evaluation owner
upstream design ../../agents/skills/research-workflow.md selection and final-evaluation boundary
upstream design ../experiments/experiment-critical-review.md evidence and claim limits
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/opst.rs OPST curriculum and training APIs
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/opst_native.rs OPST behavior evidence
@dependency-end
-->

# OPST implementation boundary

## Reader map

- **Purpose:** connect OPST's generated curriculum and weight update to the
  existing instruction-evaluation path without calling prompt revision or
  read-only evaluation a trainer.
- **Sections:** source/method, code boundary, curriculum handoff, local CPU
  backend limits.
- **Boundary:** the local reference model proves mechanism only; production LLM
  adapters and effectiveness remain unverified.

## Scope and source

This implementation follows Sick et al., [*On-Policy Self-Training: Data-Free
Self-Improvement in Large Language Models*](https://arxiv.org/html/2610.32770v1),
arXiv:2610.32770v1 (2026-10-23). The method claims below use Sections 3.2–3.6
and Appendix A.5, read on 2026-12-17. Table 3 reports an out-of-domain
MATH-500 decline from 56.5 to 51.6 for the all-domain mixture; self-consistency
is therefore not treated as answer correctness or evidence of general benefit.
The implementation does not reproduce the paper's model, benchmark results, or
training environment. The paper does not state an optimizer or its parameters in
the cited method/algorithm sections; the local fixture's AdamW settings are
explicit inputs and are not presented as a reproduction recipe.

The Issue records that its 2026-10-27 source check found no official code link.
This implementation did not re-run that repository search. It uses the paper's
published method equations and does not depend on an external model download.

## Method and code boundary

For each problem $x_i$, privileged information is $z_i=(r_i,a_i)$. The
student samples its own rollout $y_i$ using the question only. At each valid
student prefix, the EMA teacher evaluates that same prefix with $z_i$ added.
With $p_{i,t}$ the student distribution, $q_{i,t}$ the teacher distribution,
$m_{i,t}=\alpha p_{i,t}+(1-\alpha)q_{i,t}$, and padding mask $M_{i,t}$, the
training loss is

$$
D_\alpha(p\|q)=\alpha\,\mathrm{KL}(q\|m)+(1-\alpha)\,\mathrm{KL}(p\|m),
\qquad
\mathcal L=\frac1B\sum_i\frac{\sum_t M_{i,t}D_\alpha(p_{i,t}\|q_{i,t})}
{\sum_t M_{i,t}}.
$$

The default coefficient is \(\alpha=0.8\). Teacher parameters are initialized
from the student and, after each student optimizer step, updated as
\(\phi\leftarrow(1-\beta)\phi+\beta\theta\), with default \(\beta=0.05\).
The returned and evaluated checkpoint is the EMA teacher. The implementation
computes the exact derivative of the displayed objective with respect to student
logits; teacher distributions are constants during each update. No gradient is
applied to the teacher. Each example receives one student rollout per optimizer
step, as in Appendix A.5. `None` rollout positions are padding and are omitted
from both loss and token normalization.

| Existing instruction-evaluation path | OPST path |
| --- | --- |
| `agents/skills/empirical-prompt-tuning.md` revises candidate instruction text and compares behavior before adoption. | `CurriculumBackend` and `run_curriculum_round` emit problems, privileged information, verification results, rollout consensus, rejection reasons, cost, and provenance. |
| `.codex/agents/skill_evaluator.toml` materializes a fresh read-only, artifact-only evaluator; it receives no expected answer. | `CurriculumReport::skill_evaluation_scenarios` projects only accepted question text and ID as packet seeds. |
| `run_evaluation.rs` scores selected run-bundle artifacts; it has no model logits or optimizer state. | `OpstTrainer` updates student weights against teacher distributions and carries optimizer, EMA, RNG, and data identity through checkpoints. |
| State is the current/candidate instruction and its run evidence. | State is the student/teacher weights, optimizer moments, round data digests, and seen problem IDs. |

| Method item | Implementation boundary | State / data flow | Validation |
| --- | --- | --- | --- |
| Topic-seeded generation | `CurriculumBackend::generate` | Topic in; question, rationale, and candidate answer out | Fixture checks the generated answer never enters solver call arguments |
| Pseudo-verification | `CurriculumBackend::solve_fresh`, `paraphrase`, `solve_paraphrase` | Fresh solver receives only question; paraphrase solver receives only paraphrased question | Exact task comparator fixture rejects changed answers |
| Difficulty/duplicate gates | `run_curriculum_round` | Multiple student answers are compared to candidate; exact question hashes persist across rounds | Easy, unstable, and repeated candidates have separate rejection reasons/counts |
| Evaluator handoff | `CurriculumReport::skill_evaluation_scenarios` | Accepted question and ID only; no rationale, candidate answer, oracle answer, or rollouts | Serialized projection test checks answer/PI fields are absent |
| OPST token objective | `OpstTrainer::train_round`, `skew_js_from_logits` | Student samples on question-only state; frozen EMA teacher reads same prefix plus rationale/answer | Hand-computable equal-distribution case, masked token count, and weight update |
| Student optimizer / EMA | `CpuLinearCausalLm::apply_logit_gradients`, `ema_from` | Explicit AdamW state; teacher receives the specified convex update after each step | Weight and EMA state transition assertions |
| Resume | `OpstCheckpoint`, `resume` | Model weights, teacher weights, optimizer moments/step, random state, curriculum lineage and round IDs | Interrupted and uninterrupted CPU fixture paths yield the same checkpoint |
| Baseline objective | `TrainingObjective::SftGeneratedAnswer` | Uses the same candidate answer as a next-token target | Objective is named in the request and report; it is not labeled OPST |

## Curriculum and existing evaluation route

`run_curriculum_round` is an explicit API, not an always-on role. The selected
backend supplies each model call and its usage record. The selector requires a
task-owned `AnswerComparator`; the built-in exact comparator compares raw strings
without normalization. It retains rejected observations and counts generation,
duplicate, pseudo-verification, difficulty, oracle-disagreement, and usage
totals. Oracle disagreement is reported independently and never silently turns
self-consensus into correctness.

The scenario projection can be used as the scenario seed when the existing
empirical skill-evaluation owner prepares its normal answer-free Scenario Packet.
That evaluator remains fresh, read-only, and artifact-only. It is not converted
to a trainer, and this projection is not itself a complete frozen Scenario
Packet or a final evaluation set. The final evaluator does not receive training
answers or privileged information.

Use `FilterMode::NoFilter`, `PseudoVerificationOnly`, or
`PseudoVerificationAndDifficulty` to select the three requested selection
conditions. Pair them with `TrainingObjective::SftGeneratedAnswer` or
`OpstSkewJs` using the same selected curriculum and token budget when doing a
controlled method comparison. This API records usage supplied by the selected
backend; unknown token/cost fields remain unknown.

## Local CPU backend limit

`CpuLinearCausalLm` is a small, native Rust autoregressive categorical model.
Its logits are a trainable linear map over question-token counts,
privileged-token counts, and the previous generated token, with BOS represented
by an input-only sentinel. It exercises actual
student weights, gradient updates, optimizer state, teacher EMA, padding masks,
sampling state, and checkpoint resume without a model download or third-party
tensor dependency. Its whitespace vocabulary is strict and bounded to 32
tokens; the trainer is bounded to 8 problems, 8 steps, 16 generated tokens, and
8 rounds per request.

This reference model is not a transformer and has no adapter for a pretrained
Gemma, Qwen, or other LLM checkpoint. The selected AgentCanon Rust crate had no
declared trainable tensor/model backend or token-logit/optimizer route at the
start of this change, and crates.io was unreachable during inspection. Thus the
CPU fixture establishes that the OPST update path changes actual trainable
weights; it does not close production LLM checkpoint interoperability, live
model-backed curriculum generation, benchmark comparison, regression
evaluation, or effectiveness. Those claims remain unverified and must not be
inferred from this fixture.

## Bounded A/B and regression fixture

`generated_cpu_curriculum_compares_opst_and_sft_at_equal_budget_and_tracks_regressions`
in `tests/opst_native.rs` generates four addition questions from the topic using
the bounded arithmetic fixture, verifies them, and samples the student model's
rollouts. The question generator is procedural; it is not an LLM. OPST and SFT
then use the same four accepted rows, seed 17, initialization, optimizer
settings, and one optimizer step. Both consume eight unmasked tokens. The fixture
sets its initial question weights so `add` predicts `4` and `subtract` predicts
`0`, making the held-out probes correct before training. This is a constructed
prior for the regression check, not a general-purpose base model.

The held-out addition prompts are `2 plus 2` and `1 plus 3`; the OOD subtraction
prompts are `4 minus 4` and `3 minus 3`. Neither appears in the four training
rows. In this run, baseline, OPST EMA, and SFT EMA each scored 2/2 exact-match
on both sets. Each objective increased first-answer-token NLL on both held-out
cases and both OOD cases. The test prints each case's predictions, exact-match
status, and NLL delta as one JSON record. This small result shows that equal
token budgets and per-case regressions are observable; it does not estimate
large-model quality or prove a general regression rate.
