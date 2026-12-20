# experiment-lifecycle
<!--
@dependency-start
contract skill
responsibility Owns experiment run identity, lifecycle state, reproducibility core, and explicit rerun/publication decisions without owning artifact files or report prose.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable experiment and report structure contract
upstream design prose-reasoning-graph.md prose graph experiment-plan diagnostics overlay
@dependency-end
-->

## Method

Account for all requested models, conditions and update counts. Derive the
evidence needed from the final decision. Use existing results when sufficient.
Resolve consequential ambiguities in acceptance before launching more work.

Run an explicitly requested measurement or one that can change the decision.
For long runs, explain what shorter runs miss, when the signal becomes
observable and the basis for expected duration. Preserve agreed coverage and
stopping rules. Use [grounded settings](computational-optimization.md#hyperparameter-selection)
and justify [optional changes](computational-optimization.md#before-optional-changes).

Use the project runner and retain the source, configuration, command and outcome.
For submission, return the acknowledgement and result destination. For completion,
follow notifications or the publication schedule. Diagnose a failure before
rerunning and identify any changed condition.

## Topic boundary

Keep orchestration, per-case logic, artifacts and rendering with their project
owners. For a managed experiment, use the registered command:

```bash
tools/bin/agent-canon run-managed-experiment \
  --topic <topic> --variant <variant> --skip-report-init -- <project run command>
```

Follow [result retention](retention.md) when removing code or invalidating results.
For an experiment branch, record its origin, purpose and difference and complete
the [paper-level report](report-writing.md).
