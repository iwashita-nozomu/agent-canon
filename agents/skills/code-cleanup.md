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

Compare existing paths, tracing actual entry points, callers, tests and generated views. Preserve abstractions that own behavior, meaning or shared work. For migration and retirement use [implementation](../canonical/CODEX_IMPLEMENTATION.md#5-implementation); for structure use [refactoring](refactor-loop.md); for numerical terms use [governing invariants](computational-optimization.md#remove-unsupported-stabilization).
