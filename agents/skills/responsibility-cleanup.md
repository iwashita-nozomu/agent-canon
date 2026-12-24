# responsibility-cleanup
<!--
@dependency-start
contract skill
responsibility Routes responsibility-unit cleanup from structure observation through owner dispatch, integration, and re-review.
upstream design ./README.md shared public skill canon and source maintenance
upstream design ../../documents/design/responsibility-cleanup.md responsibility-unit cleanup contract
upstream design ./structure-refactor.md structure-first ownership repair
upstream design ./refactor-loop.md behavior-preserving refactor route
upstream design ./agent-orchestration.md dispatch and review routing owner
upstream design ./task-routing.md compact route selection owner
downstream implementation ../../.codex/personal/skills/responsibility-cleanup/SKILL.md runtime discovery shim
downstream implementation ./catalog.yaml public skill registry
downstream implementation ./skill-dependencies.yaml public skill dependency DAG
downstream implementation ../../.codex/config.toml host skill configuration
@dependency-end
-->

## Route

Identify source, consumers and generated paths for each capability. A repository-wide request includes tracked paths (`git ls-files`) and the requested local state; use [project review](../internal-routines/project-review.md) for ownership gaps.

## Duplicate implementation retirement

Keep the owner that covers required behavior. [Migrate consumers and retire obsolete paths](../canonical/CODEX_IMPLEMENTATION.md#5-implementation) together, then verify the preserved behavior at the actual entry points. Use [code cleanup](code-cleanup.md), [document cleanup](document-canon-cleanup.md), [environment cleanup](environment-cleanup.md), or [skill distribution](README.md#updating-skills) for domain-specific rules.
