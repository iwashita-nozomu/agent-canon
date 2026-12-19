# dependency-analysis

<!--
@dependency-start
contract skill
responsibility Documents dependency-analysis for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../canonical/CODEX_WORKFLOW.md defines workflow gate usage
upstream design ./catalog.yaml registers this public skill
upstream design ../../documents/tools/lsp_code_analysis.md owns LSP relation evidence and capability limits
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/scip_index.rs owns native SCIP index and bounded query operations
@dependency-end
-->

## Reader Map

- Purpose: locate causal code and use dependency evidence to decide the owner,
  edit, and validation.
- Use When: a repair's cause is unresolved, or a dependency question can change
  the requested decision. Start with [Method](#method).
- Boundary: dependency headers, code-symbol relations, and text-search matches
  answer different questions; keep their evidence distinct.

## Purpose

Choose the smallest useful evidence for a cause or dependency question. Start
from the requested target and its contract, then investigate further only where
the result could change the selected owner, edit, or validation.

## Use When

- A requested diagnosis or repair has no established causal code or mechanism.
- A dependency manifest or edge is changed or disputed.
- A possible code reference or dependency may affect the requested scope.
- An explicit cross-module/API change needs an execution order or affected
  consumer identified.

## Method

When the cause is open, use the following investigation to support a judgment
or choose a repair. Reuse current cause evidence and follow the governing
contract for new implementation and explicitly agreed replacements.

1. Start with the requested path and its contract or relevant diff. Check a
   likely directory name as a path with `rg --files -- <name>`. Use it as the
   path argument for searches within that target. If the path is missing or
   leaves a question open, widen to the smallest scope that can answer it.
2. Identify the question that remains open. A filename, search hit, stack frame,
   or error-reporting site alone does not establish ownership or cause.
3. Select only evidence that can resolve it. Keep manifest edges, code-symbol
   relations, and text-search candidates separate: a header edge is not a call
   graph, a symbol reference does not prove runtime reachability, and a text
   match does not establish that a file owns the behavior.
4. For a failure, compare expected and actual inputs, state, and outputs.
   A working neighboring path can supply a hypothesis: align its input
   assumptions, API action, and outcome with the reported path, then inspect
   the difference that could change the outcome.
   When the target provides a command that exercises the symptom, run it on
   the reported input and any comparison inputs needed to identify the cause.
   When the request calls for a batch, run the reported case and its
   comparison checks together in one shell tool call. Within a batch,
   capture each exit code immediately, print it with the condition label,
   and continue with the remaining checks. For example,
   `check_rc=0; command || check_rc=$?` captures the result under `set -e`.
   Trace the relevant path from source and available observations to the
   expression, branch, call, state update, or missing operation that produces
   the difference, rather than stopping where the error becomes visible.
   Record the revision, path, symbol or block, and the supported chain from
   input/state through that operation to the observed effect in the existing
   task record. If the cause is uncertain, identify what each relevant
   explanation predicts and compare cases that isolate the predicted condition.
   When the result conflicts with a prediction, update the explanation and run
   the next useful check from the new evidence. A sufficient source derivation
   can settle the question. If useful checks are exhausted or blocked, report
   the remaining uncertainty and what evidence would resolve it.
5. When a problem affects the requested result, derive the required final
   state from its governing contract and change the supported cause at its
   owner.
   For code changes, check affected definitions, references, and callers, and
   fix concrete related problems within scope. Use the [LSP route](../../documents/tools/lsp_code_analysis.md)
   only if unresolved symbol relations could change the repair or its validation.
   Compare the resulting diff with changed and retained guarantees, and use the
   selected validation route.
   Do not turn an unresolved cause into a symptom-level fix or require inspecting
   all related code before the located repair.

Inspect historical assets when a concrete question about reuse, continuity,
or a suspected missing predecessor could change the repair.

## Conditional evidence routes

- For dependency-header format, graph semantics, or owner-tool questions, use
  [dependency-manifest-design](../../documents/design/dependency-manifest-design.md)
  and its existing check commands.
- When repository-wide symbol/reference evidence could change scope, use the
  project's supported native relation source. AgentCanon's bounded SCIP query
  is available when a suitable index exists:

  ```bash
  tools/bin/agent-canon scip-index query \
    --root . \
    --runtime-root <external-runtime-root> \
    --index <runtime-relative-path>/index.scip \
    --path <source-path>
  ```

  Index creation and language support follow the existing
  [SCIP owner](../../documents/tools/scip_index.md). An unavailable or partial
  relation source leaves that relation unverified; it does not prove absence.
- When source search is the starting point, treat matches as candidates. Expand
  to a responsible edit scope only when source ownership or the governing
  contract requires it.

## Conditional cross-module resolution

For an explicit cross-module/API change, inspect only the involved roots and
edges. Distinguish source/API/build dependencies from repository pin edges;
use the needed order and affected consumers in the current conversation when
they determine implementation or validation order. Keep using the established
cross-module handoff when this route needs it.

## Interpretation

Use only what the selected evidence establishes. Failed or unsupported relation
queries, missing fields, and incomplete indexes remain verification gaps rather
than evidence of no dependency. Keep code relations separate from manifest
edges even when both inform one scope decision. Preserve the observed input,
source location, causal reasoning, and remaining uncertainty in the current
context when they affect the action. Before reporting a link to the cause,
read the current source with line numbers (for example, `nl -ba <file>`).
Match the link's path and line to the statement that the finding describes.
If LSP relation evidence is selected, follow its capability limits in
[lsp_code_analysis.md](../../documents/tools/lsp_code_analysis.md).

## Conditional review

If findings-first review is selected after the owner is known, use
[change-review](change-review.md). For dependency evidence needed by an existing
cross-surface plan, use its current handoff; do not require a new packet schema
or fixed field list.
