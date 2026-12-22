# Agent report templates

<!--
@dependency-start
contract template
responsibility Describes reusable report structures after custom run-bundle retirement.
upstream design ../../agents/canonical/ARTIFACT_PLACEMENT.md selected report placement
upstream design ../../agents/skills/report-writing.md report preparation
downstream reference ./_partials/reader_map.md reader guidance
downstream reference ./_partials/review_contract.md review evidence guidance
@dependency-end
-->

Use a template when the selected writing or review task needs that artifact.
Choose the existing project owner and include the sections that express its
purpose, inputs, findings and evidence. Templates do not require task manifests,
progress files, schedules, approval receipts or a report for every role.

Codex provides agent collaboration. Git and the conversation carry task scope
and handoff. The former AgentTeam renderer and automatic run-bundle generation
are retired. Existing archived reports remain readable through their archive
owner.

The `_partials` directory contains shared reader and review structures. Reuse
that content when useful; no active run or template expansion is required.
Mathematical assumptions, proof obligations and experiment artifacts retain
their domain owners. A report describes actual results and their limitations.

[専門レビューの共通様式](specialist_review.md) は、成果物・ベンチマーク・データ再利用・機械学習・再現性・科学計算を扱います。
