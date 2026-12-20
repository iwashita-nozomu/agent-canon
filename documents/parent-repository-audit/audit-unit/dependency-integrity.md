# Dependency Integrity Audit Unit
<!--
@dependency-start
contract design
responsibility Audits dependency headers, graph direction, manifests, and full-tree dependency evidence.
upstream design ../README.md owns unit closure and evidence separation
upstream design ../../../agents/internal-routines/README.md owns internal dependency route
upstream implementation ../../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs owns selected-header validation
downstream implementation ../../../agents/skills/dependency-analysis.md repairs dependency evidence
@dependency-end
-->

## Reader Map

Read tracked headers and manifest graph across the whole tree; reports are evidence, not the source.

## Owner Responsibility

`dependency-analysis` が dependency manifest、header、import/code dependency、graph
review の owner です。

## Invariant

各 human-authored text file の header が責務、upstream、downstream を正しく示し、
self-reference、cycle、孤立 manifest、古い header 形式がない。dependency edge は
実装、design、skill、tool の読解順と変更影響を表す。

## Evidence Sources

Tracked dependency header、native `check-dependency-headers`、dependency graph と repo-wide review。

## Repair Route

`dependency-analysis` が既存 checker で header/edge の正本を修正。新規 checker は不要。

## Validation

形式、全 tree、cycle/self/orphan を静的に検証。動的 import は必要な場合だけ owner-native command。

## Close Condition

対象 header/graph が pass し、設計・実装・skill/runtime の責務対応を readback。

## Related Change Surfaces

`surface:dependency.headers`、`surface:dependency.graph`、`surface:dependency.manifests`。
header、dependency map、graph、import boundary を変更した同じ PR で本 unit を更新します。

## Legacy Migration IDs

PRA-C025 PRA-C026 PRA-C027 PRA-C028 PRA-C029 PRA-C030 PRA-C031 PRA-C032 PRA-X018 PRA-X019 PRA-X020 PRA-X021
