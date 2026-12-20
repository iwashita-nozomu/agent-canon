# Templates And Generated Boundaries Audit Unit
<!--
@dependency-start
contract design
responsibility Audits templates, generated artifacts, reports, memory, notes, and source/evidence separation.
upstream design ../README.md owns canonical source versus generated evidence boundary
upstream design ../../rule/README.md owns document placement rules
upstream implementation ../../../agents/skills/document-canon-cleanup.md owns stale and duplicate document repair
downstream implementation ../../../agents/skills/result-artifact-writeout.md owns durable evidence writeout
@dependency-end
-->

## Reader Map

Classify source, templates and projections before reading evidence; do not promote generated output to policy.

## Owner Responsibility

`document-canon-cleanup` が文書の正本/非正本分類と重複整理を所有し、`result-artifact-writeout`
が必要な evidence/report の保存形式を所有します。

## Invariant

template は利用側の初期 surface だけを定義し、generated report、inventory、eval、memory、
notes、state、run bundle は canonical policy を上書きしない。artifact の保存先と source
path が明示され、source と parent-specific evidence が分離される。

## Evidence Sources

Template、evidence、report、note/state と root rule、inventory、artifact manifest。

## Repair Route

`document-canon-cleanup` と `result-artifact-writeout`。生成物の手編集で正本を作らない。

## Validation

分類、source link、manifest、重複/旧文書を静的に確認。保存契約が不明なときだけ producer。

## Close Condition

Source、親証拠、生成物が一意に分かれ、path/manifest/readback が一致。

## Related Change Surfaces

`surface:templates.generated-boundary`、`surface:evidence.artifacts`、`surface:docs.canon`。
template、artifact schema、generated projection、document placement の変更時だけ本 unit を更新します。

## Legacy Migration IDs

PRA-M01 PRA-M02 PRA-M03 PRA-M04 PRA-M05 PRA-M06 PRA-M07 PRA-M08 PRA-C043 PRA-C044 PRA-C045 PRA-C046 PRA-C079 PRA-C080 PRA-C081 PRA-C082 PRA-C083 PRA-C084 PRA-C085 PRA-C086 PRA-C101 PRA-C106 PRA-C107 PRA-C108 PRA-C109 PRA-C110 PRA-X027 PRA-X045 PRA-X046
