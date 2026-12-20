# computational-optimization

<!--
@dependency-start
contract skill
responsibility Documents computational optimization workflow for numerical algorithms.
upstream design ../canonical/skills.md skill canon registry
upstream design research-workflow.md research-backed change boundary
upstream design literature-survey.md primary-source search and applicability
upstream design experiment-lifecycle.md experiment execution and rerun boundary
upstream design test-design.md adversarial test design boundary
upstream design ../../documents/design/semantic-responsibility-contract.md semantic obligation and verification-owner contract
downstream implementation ../../.codex/personal/skills/computational-optimization/SKILL.md Codex discovery shim
@dependency-end
-->

## Purpose

Clarify the mathematical contract and evidence needed for numerical optimization,
solvers, derivatives, constraints, convergence, and numerical performance work.
Fit the detail to the requested behavior; there is no mandatory field packet for
every numerical question.

## Use When

- A change or diagnosis concerns an optimizer, solver, preconditioner, objective,
  residual, constraint, derivative, stopping rule, tolerance, or numerical status.
- A convergence regression, non-finite result, or numerical performance claim is
  in scope.
- Selecting or diagnosing numerical or training hyperparameters is in scope.
- Implementing a numerical formula or removing unsupported stabilization is in scope.

## Loss changes

Read the current loss from its defining equation or implementation. Open with
the specific change and its reason. Explain what the old and new terms penalize
or reward, and which existing terms the revised formulation makes unnecessary.
Show the resulting formula.
For a property that affects the answer, derive its value or condition from the
definition and substitute the actual model or loss. When observed behavior
determines the answer, run a check that can settle it.

For a loss-only specification, write the scalar computation from the agreed
inputs. Define the necessary indices, summation ranges, weights, normalization,
and assumptions so the reader can implement the formula.

## Mathematical fidelity

For a question about a specification, first state the implication to decide
from its premises to the requested property. Check each premise used in the
reasoning against the governing definitions, assumptions, and domain. When a
condition is left open in the starting material, follow relevant terms or
equations to the owning source before deciding.
Match symbols, domains and assumptions to existing results. Cite the applicable
equation or lemma and derive the remaining step. When the task asks for a
self-contained proof, give the shared derivation once and refer back to it.
Derive the implication or construct a counterexample. State the direction
proved. A condition shown to imply the property is sufficient. Claim
necessity only after deriving that condition from the property. When the
definition gives an exact criterion, use that criterion throughout the answer.
Substitute the counterexample into the original premises before using it:
check the stated domain, normalization, and constraints. When the input is
required to be in the range of a map, compute it from an admissible reference
point using that map. Then compare the candidate's value at that fixed input.
To refute a guarantee, compute the property in an admissible case and show
the mismatch explicitly. Verify numerical reductions
by expanding the original expression or substituting into it. For example,
minimize $L(u,v)=(u-1)^2$ with
$u\in\mathbb R$ and $v\ge 0$. Both $(1,0)$ and $(1,1)$ are in the stated
domain and give $L=0$, so the loss fixes $u=1$ and admits multiple values of $v$.
Structure a specification answer around its evidence and verdict. Give the
source-checked premises and derivation or admissible counterexample. End with
one sentence stating whether the requested property follows and why.
Numerical checker programs, including temporary scripts, are prohibited.
For a question about the result of a particular run, inspect its actual output
or perform the needed calculation.

Implement the agreed equations, relevant assumptions, valid inputs, derivatives
and update/stopping rules. Carry only premises needed for this change; refer to
the existing mathematical owner for the rest. Trace each correction to that
formulation before coding. A numerical symptom, a passing test, a library default
or an existing implementation does not supply approval for a different method.

Epsilon denominators, clipping/floors, diagonal jitter, ridge terms, damping,
fallback inverses and non-finite replacement can change the problem or its
failure meaning. Add them only when required by the agreed method; otherwise
present the proposed mathematical change and obtain agreement first. Fix source-
or specification-proven errors directly within the agreed contract.

Equivalent evaluation is an implementation choice when it preserves the function,
domain, derivatives and required update/failure behavior. Explain that equivalence
and use the selected numerical oracle; do not introduce an unrequested parameter
or alter the test tolerance to make the result pass. Preserve required input and
memory-safety boundaries.

## Core Method

Apply [the common implementation sequence](../canonical/CODEX_IMPLEMENTATION.md#5-implementation) and [mathematical fidelity](#mathematical-fidelity):

1. Trace the first mismatch to the agreed equations and consumed inputs. For iterations, check update, accepted step, stopping quantity and terminal status; a NaN is a symptom, not a cause.
2. Choose the complete repair, existing provider and independent oracle. Use [method choice](#method-choice) for open methods, [decision order](agent-orchestration.md#decision-order) for changes to the agreed method/domain/acceptance, and [the optional-change check](#before-optional-changes) only when adding an optional mechanism.
3. Update affected callers, remove superseded terms and exclusive flags/helpers, and move retained guarantee checks to the remaining API. Preserve method components, valid inputs, and safety.
4. Verify the final computation with an independent reference or invariant, including inputs affected by removed corrections. Preserve the oracle and tolerance, and report actual backend/status; non-finite results, constraint violations, `max_iter` and `not_converged` remain failures.

Convergence depends on the implemented update and stop rule under stated assumptions; do not introduce proof-only state or diagnostic gates. GPU evidence follows the requested execution contract. Use [performance comparisons](#performance-claims) only where relevant.

## Method choice

Start the argument from the governing equations, valid inputs, and the criterion
the method must satisfy. Derive what the current method and plausible alternatives
guarantee under those premises. A derivation or an admissible counterexample can
settle applicability. When using a result from the literature, identify which
premises of that result hold here and what follows. Use
[literature-survey](literature-survey.md) when a missing result matters.

State the preferred method, the reasoning for its advantage under the chosen
criterion, and the scope of the conclusion before implementing. If the premises
leave the choice open, state what follows under each relevant condition and
identify the unresolved premise that could change the decision. Use comparable
observations for empirical premises such as runtime. A specified method or a
repair established by the governing equations can proceed directly.

## Before optional changes

Use this branch at the repair-decision step only when adding an optional numerical
or performance mechanism. Reuse actual baseline results/failures from the agreed
method, established defaults and authorized runner. Keep its required line search,
preconditioner and other components. Compilation, smoke exits, predictions and
environment failures do not establish a numerical deficiency.

Tie the candidate to the observed deficiency, cause or explicit hypothesis, and
the quantity that can test it. Preserve inputs, oracle, stopping and failure
meaning; obtain agreement for changes to the agreed mathematics. Speculative
epsilon, clipping, damping, scaling, cache and parallel variants stay out of the
baseline. If execution is held/unavailable, report the gap and defer that optional
change while continuing independent authorized work. Reuse valid existing runs.

Source/specification-proven repairs and removal of a known-invalid correction can
proceed directly. They need no run of the known-invalid code, performance benchmark
or execution of a theory-only request.

## Hyperparameter selection

If the evidence calls the method into question, use [Method choice](#method-choice)
first. Once the method is grounded, work backward from the numerical outcome
the setting must support. Propose one initial setting grounded in the agreed
setting, the method's equations or bounds, a relevant measured scale, or a
documented setting under matching conditions. For example, use the update size
relative to parameter scale when it determines the learning-rate choice. When
the choice depends on an unknown quantity, derive how it constrains the setting.
Use existing evidence or measure that quantity on a representative input or a
short run with the single baseline setting when its value determines the choice.
If that run fails, trace the cause before adjusting the setting.

Present and run hyperparameter comparisons only when the user explicitly
requests one. Preserve the requested settings, comparison conditions, and run
lengths. Reuse comparable results and choose justified candidates where the
user has left the choice open. Match inputs, initialization or seed, metric,
and budget as applicable. Use the run length needed to answer the requested
question, such as long-run stability.

## Remove unsupported stabilization

Use the [core method](#core-method) once. Show where the correction changes values, derivatives, updates, or status relative to the agreed problem; missing history is not evidence. Retain required regularization, line search, preconditioning, equivalent evaluation and safety checks. Restore the agreed computation or failure, retire exclusive support with its callers, and verify with valid inputs affected by the old correction while retaining the independent oracle.

## Performance claims

Only for performance work, compare the same mathematical problem, initial state,
stopping policy, workload and dtype/backend. Separate numerical trajectory and
algorithmic work from compile, iteration, transfer and synchronization costs;
total time alone does not identify a cause. For iterative solvers, read existing solver traces and measure components with the
project profiler (for example, `perf stat` on Linux). Follow the
[numerical performance review](../../documents/experiments/experiment-critical-review.md). Ordinary numerical correctness and cleanup need no
performance comparison.

## Related Skills

- Use [`algorithm-proof-exploration`](algorithm-proof-exploration.md) when proof
  obligations should guide an algorithm choice or change, and
  [`formal-proof-workflow`](formal-proof-workflow.md) when a formal claim needs
  checker-backed status.
- Use [`research-workflow`](research-workflow.md) for external method comparisons;
  [`experiment-lifecycle`](experiment-lifecycle.md) and
  [`result-artifact-writeout`](result-artifact-writeout.md) for a concrete run
  protocol and its results.
- Use [`test-design`](test-design.md) only when a concrete test-owned runtime risk
  remains after the mechanism and existing validation are understood. Use the
  [semantic responsibility contract](../../documents/design/semantic-responsibility-contract.md)
  when a change crosses owners and its obligations need allocation.
- For JAX loop implementation details, consult
  [the JAX rules](../../documents/conventions/python/15_jax_rules.md) only when
  that implementation route is selected.
- Route numerical behavior review to `scientific_computing_reviewer`, performance
  claims to `benchmark_reviewer`, and language-specific implementation diffs to
  `$python-review` or `$cpp-review` as applicable. Non-numerical C++ performance
  stays on the C++ review route.
