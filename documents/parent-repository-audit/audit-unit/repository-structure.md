# Repository Structure Audit Unit
<!--
@dependency-start
contract design
responsibility Audits required repository path existence and filesystem kinds without duplicating path ownership.
upstream design ../README.md owns the parent audit surface and tracked-tree evidence semantics
upstream design ../../structure/repo-structure-contract.toml owns expected repository path existence and kinds
upstream design ../../../responsibility-scope.toml owns the canonical path owner/class relation
upstream implementation ../../../tools/runtime/dispatch/agent-canon/src/parent_repository_audit.rs enumerates semantic audit units
downstream implementation ../../../agents/skills/structure-refactor.md repairs structure ownership
@dependency-end
-->

## Reader Map

Read path existence/kind from the structure contract and ownership from the scope map.

## Owner Responsibility

`structure-refactor` が親 repository の root、directory、README、external source-clone 境界を
所有します。`responsibility-scope.toml` が一般 path owner/class の唯一の source であり、
`repo-structure-contract` は required/optional path の existence/kind だけを判定します。

## Invariant

structure contract の required path が存在し、kind が一致し、path escape がない。
external source clone 内部は親 tree に混ぜず、generated report を source structure と誤認しない。
一般 path の owner/class と audit-unit selection を別の path map として重複保存しない。

## Evidence Sources

Structure contract、responsibility scope と各 native checker、および audit list。

## Repair Route

`structure-refactor` が存在/kind を structure 側、所有者を scope 側で修正。audit selector に path pattern を足さない。

## Validation

各静的 contract を一回。静的に不明な項目だけ最小 runtime command。

## Close Condition

両 contract と対象 path の再読が一致。audit unit の coverage/overlap はゲート外。

## Related Change Surfaces

`surface:repo.structure`、`surface:responsibility.scope`。structure contract、directory
README、ownership relation のいずれかを変更した同じ PR でこの unit の関係を確認します。

## Legacy Migration IDs

この新設 unit に直接対応する legacy metadata、checkbox、command はありません。
legacy checklist の全 ID は他の owner unit へ一回だけ移行されています。
