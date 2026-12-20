# code-cleanup

<!--
@dependency-start
contract skill
responsibility Removes obsolete code and support by owning responsibility and reachability.
upstream design ../../documents/design/responsibility-cleanup.md retirement and consumer migration
upstream design ./dependency-analysis.md unresolved dependency and cause investigation
upstream design ./refactor-loop.md structural migration
upstream design ./change-review.md changed contract review
downstream implementation ../../.codex/personal/skills/code-cleanup/SKILL.md runtime discovery shim
downstream implementation ./catalog.yaml public skill registry
downstream implementation ./skill-dependencies.yaml public skill dependency DAG
@dependency-end
-->

## Route

Trace the requested behavior through callers, public entry points, generated
views and tests. Compare existing implementations before choosing what to
keep. Preserve abstractions that own behavior, domain meaning or shared work.

Use [implementation and deletion](../canonical/CODEX_IMPLEMENTATION.md#5-implementation)
to migrate callers and remove obsolete code, forwarding wrappers and related
artifacts. For numerical corrections, apply the
[governing invariants](computational-optimization.md#remove-unsupported-stabilization).
For structural changes, use [refactor-loop](refactor-loop.md).
