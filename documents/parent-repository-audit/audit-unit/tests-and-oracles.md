# Tests And Oracles Audit Unit
<!--
@dependency-start
contract design
responsibility Audits necessary and sufficient tests, regression oracles, and native validation selection.
upstream design ../README.md owns static-first and validation boundaries
upstream design ../../runtime/runtime-profiles-and-check-matrix.md owns profile-specific validation
upstream implementation ../../../agents/skills/test-design.md owns unresolved oracle design
downstream implementation ../../../agents/skills/python-review.md and ../../../agents/skills/cpp-review.md own native test repair
@dependency-end
-->

## Reader Map

Trace changed mechanisms to their invariant and existing test oracle; route unresolved oracle design to `test-design`.

## Owner Responsibility

`test-design` は unresolved oracle、specification、regression、failure-mode の設計を
所有します。実装言語の owner skill が test の修正と native execution を所有します。

## Invariant

必要な test は production contract と対象 failure mode を検証し、十分性を超える全 suite、
未関係の fixture、test-only production branch、oracle の無根拠な緩和を追加しない。

## Evidence Sources

Production invariant、既存 test/runner、profile matrix、未解決時の oracle packet。

## Repair Route

未解決の oracle は `test-design`、実装は `python-review` / `cpp-review`。静的に閉じる項目はテスト追加なし。

## Validation

対象言語・契約に必要な最小 native test と既存 regression。不要な全 CI・Docker build は実行しない。

## Close Condition

Oracle が invariant に対応し、test 出力と対象 source が一致。実行不能は `repair_blocked` を記録。

## Related Change Surfaces

`surface:tests.oracle`、`surface:runtime.validation`、`surface:code.behavior`。production
contract、test oracle、validation matrix、test routing の変更時だけ本 unit を更新します。

## Legacy Migration IDs

PRA-C050 PRA-C051 PRA-X034
