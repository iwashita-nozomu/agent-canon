# Experiment Result Retention Planning
<!--
@dependency-start
contract skill
responsibility Owns read-only retention planning for existing experiment results and delegates run state, artifact identity, and archive serialization.
upstream design ../canonical/skills.md public skill registry and visibility contract
upstream design ../../documents/experiments/result-log-retention-and-visualization.md shared result retention policy
upstream implementation ./catalog.yaml public skill identity and routing metadata
downstream design ./experiment-lifecycle.md experiment run-state and publication owner
downstream design ./result-artifact-writeout.md concrete artifact identity and checksum owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/annex_retention.rs deterministic archive serialization owner
@dependency-end
-->

Use this Skill to plan retention read-only. Execution, artifact, and report
details stay with their owners.

## Procedure

For each source unit, assess role and future-use, reproducibility or interpretation value. Under caller policy choose keep, archive, external storage, deletion after use or defer. Choose representation and destination independently and only as needed for preservation.

## Topic code and result closeout

Use [removal policy](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results) for withdrawn code or confirmed errors; [archive policy](../../documents/experiments/result-log-retention-and-visualization.md#experiment-archive-and-summary-retention) governs retained results and execution source.

## Failure-closed rules

- Defer if value, destination or preservation is unknown.
- One disposition per unit unless parts need different treatment. Reuse a sufficient verified copy.
- Recommend removing working copies only after archive verification; only an authorized owner archives/deletes.

## Handoff

Return recommendations and unresolved decisions. Refer relevant run-state/artifact questions to [experiment-lifecycle](experiment-lifecycle.md) or [result-artifact-writeout](result-artifact-writeout.md); serialization stays with its owner.
