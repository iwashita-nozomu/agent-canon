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

Map each requested capability to its source, consumers and generated files.
For a repository-wide request, include all tracked paths (`git ls-files`)
and the requested local state. Use [project review](../internal-routines/project-review.md)
to resolve ownership gaps.

## Duplicate implementation retirement

Choose the implementation that covers the required behavior and has a clear
owner. Migrate consumers, regenerate derived files and retire obsolete paths
together. Use [code cleanup](code-cleanup.md) for reachability,
[document cleanup](document-canon-cleanup.md) for competing sources and
[environment cleanup](environment-cleanup.md) for dependencies.

Verify the preserved behavior across the affected entry points.
[Updating Skills](README.md#updating-skills) covers changes to registration
and distribution.
