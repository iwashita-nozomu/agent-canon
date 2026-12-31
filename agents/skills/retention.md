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

Use the caller's retention policy. Preserve the evidence needed to reproduce or interpret retained results.

## Topic code and result closeout

Use [removal policy](../../documents/experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results) for withdrawn code or confirmed errors; [archive policy](../../documents/experiments/result-log-retention-and-visualization.md#experiment-archive-and-summary-retention) governs retained results and execution source.

## Preservation

Recommend removing a working copy once a verified copy covers its remaining use.
The authorized owner handles changes. Refer run state to [experiment-lifecycle](experiment-lifecycle.md)
and publication to [result-artifact-writeout](result-artifact-writeout.md).
