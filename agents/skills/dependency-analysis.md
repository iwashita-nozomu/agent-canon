# dependency-analysis

<!--
@dependency-start
contract skill
responsibility Documents dependency-analysis for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../canonical/CODEX_WORKFLOW.md defines workflow gate usage
upstream design ./catalog.yaml registers this public skill
@dependency-end
-->

## Method

Start at the requested path and compare the expected outcome with the observed
input, state and output. Trace callers and consumers across the paths that
could explain the symptoms. Check whether a working counterpart shares their
assumptions. Use differences to distinguish competing causes.

Reproduce the reported case through the normal entry point when execution
can settle the question. For a requested batch, run all conditions in one shell
call, capture each exit code immediately (`rc=0; command || rc=$?`), and print
it with the condition. Continue through the remaining checks.

Trace the effect to the responsible expression, branch or missing operation.
Reconsider the assumptions and affected paths whenever the explanation leaves
a symptom or required outcome open. Repair the cause and verify the original
result through the affected callers.

## Conditional evidence routes

- Use `git diff --name-status -M` to trace both sides of a rename. Search hits
  identify candidates. Confirm behavior in definitions and callers, using
  [project navigation](../../documents/tools/scip_index.md) for unresolved links.
- For declared dependencies, use the [manifest rules](../../documents/design/dependency-manifest-design.md)
  and `tools/analysis/dependencies/run_repo_dependency_review.sh` when expanding
  the graph. Use `--fail-missing` where manifests are required.

## Conditional cross-module resolution

Follow API and build dependencies to affected consumers. Distinguish their
execution order from the order of repository pin updates.

## Interpretation

Connect the observed input to the operation and its effect. A partial index
leaves reachability open. Verify each source citation against the current
numbered lines, including the path and statement responsible for the effect.

## Conditional review

Use [change-review](change-review.md) for findings on the resulting diff.
