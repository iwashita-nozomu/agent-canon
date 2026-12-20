# Documentation And Design Trace Audit Unit
<!--
@dependency-start
contract design
responsibility Audits reader navigation, design correspondence, Markdown correctness, and canonical-document separation.
upstream design ../README.md owns source/evidence boundary
upstream design ../../design/README.md owns design-canon reader route
upstream implementation ../../../agents/skills/long-form-writing.md owns reader-facing document repair
downstream implementation ../../../agents/skills/md-style-check.md owns Markdown formatter and checks
@dependency-end
-->

## Reader Map

Read claims and procedures against owner links and formatting evidence; generated reports are not canon.

## Owner Responsibility

`long-form-writing` が reader-facing prose と design trace の修正を所有し、`md-style-check`
が Markdown、math、Mermaid、link の formatter/check を所有します。

## Invariant

各長文文書は目的、前提、手順、検証を単体で読め、README/index から正本へ到達できる。
stale path、旧 helper、重複 checklist、壊れた heading/list/code/link、design と実装の
trace drift がない。

## Evidence Sources

README/索引、設計と実装の対応、Markdown/math/Mermaid formatter、変更後リンクの readback。

## Repair Route

`long-form-writing` と `md-style-check`。既存の正本に統合し、inventory を第二の policy にしない。

## Validation

変更した構造、リンク、式、図、設計記述だけを対象にする。

## Close Condition

正本への到達、formatter、対象 design trace、旧移行 ID の一意性を確認。

## Related Change Surfaces

`surface:docs.design-trace`、`surface:docs.reader-map`、`surface:docs.formatter`。design、
README、Markdown formatter、audit canon の change surface を変更したときだけ本 unit を更新します。

## Legacy Migration IDs

PRA-C033 PRA-C034 PRA-C035 PRA-C036 PRA-C037 PRA-C038 PRA-C039 PRA-X022 PRA-X023 PRA-X024 PRA-X025
