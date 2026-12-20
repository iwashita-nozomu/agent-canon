# CI Hooks And Skills Audit Unit
<!--
@dependency-start
contract design
responsibility Audits CI, hooks, public skills, catalog routing, adapters, and runtime execution surfaces.
upstream design ../README.md owns unit closure and semantic routing boundary
upstream design ../../design/parent-repository-audit.md owns capability and dependency edge design
upstream implementation ../../../agents/skills/agent-orchestration.md owns orchestrator and delegation contract
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs owns skill shim projection
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/catalog/skill_dependency_graph.rs owns dependency graph projection
@dependency-end
-->

## Reader Map

Inspect CI/hook setup, canonical skills, catalog and projections; use the declared capability, owner and resolver rather than keywords.

## Owner Responsibility

`agent-orchestration` が親を orchestrator とする workflow/delegation を所有し、public skill
の catalog、adapter、dependency graph、materializer はそれぞれ owner tooling が所有します。

## Invariant

CI/hook/skill/template は canonical owner から一意に辿れ、public audit capability が
semantic route と typed tool command を持つ。shim は薄い adapter で、catalog/source skill
の投影以外の policy を持たない。writer は repair→readback→close を実行し、finding report
だけで停止しない。

## Evidence Sources

Catalog、依存 map、配布 shim、CI/hook の宣言を照合。

## Repair Route

canonical skill で手順を直し、登録変更時だけ入口を生成。

## Validation

対象の Markdown 整形。

## Close Condition

正本と利用側へ反映して readback。

## Related Change Surfaces

`surface:ci.hooks-skills`、`surface:skill.catalog`、`surface:skill.dependencies`、
`surface:skill.runtime-shim`、`surface:skill.graph`。これらの契約変更時だけ本 unit を更新します。

## Legacy Migration IDs

PRA-C040 PRA-C041 PRA-C042 PRA-C047 PRA-C048 PRA-C049 PRA-C055 PRA-C092 PRA-C093 PRA-C094 PRA-C095 PRA-C096 PRA-X026 PRA-X028 PRA-X029 PRA-X030 PRA-X031 PRA-X035 PRA-X049
