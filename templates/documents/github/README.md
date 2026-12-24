<!--
@dependency-start
contract reference
responsibility Owns canonical GitHub Issue/PR template sources and their checked-in standalone targets.
upstream design ../../../.github/AGENTS.md GitHub subtree runtime boundary.
upstream design ../../../documents/operations/issue-label-taxonomy.md issue taxonomy and routing contract.
upstream design ../../../agents/evals/README.md eval evidence and issue capture contract.
upstream design ../../../agents/skills/agent-canon-update.md AgentCanon PR workflow.
downstream implementation ./issue/config.yml GitHub Issue configuration source.
downstream implementation ./issue/agentcanon-maintenance.yml maintenance Issue Form source.
downstream implementation ./issue/eval-capture.yml eval Issue Form source.
downstream implementation ./pull-request/agent_canon.md AgentCanon PR template source.
@dependency-end
-->

# GitHub template source（GitHub template の正本）

standalone AgentCanon の Issue/PR 様式の正本です。対応先は下表のファイルで、派生先の .github は派生先が所有します。

## Reader Map

作成者は下表の様式を用い、保守担当は [更新と検証](#更新と検証) で source と standalone target の一致を確認します。

## 責務

必須欄、GitHub の認識 path、現在の状態と証拠の記録を定義します。分類と PR 手順は各正本に従います。

## 読者 map

作成者は該当様式、保守者は正本と対応先、派生先保守者は自身の .github を確認します。

## 含む内容

| canonical source | GitHub-recognized standalone AgentCanon target | format |
| --- | --- | --- |
| `issue/config.yml` | `.github/ISSUE_TEMPLATE/config.yml` | GitHub Issue configuration YAML |
| `issue/agentcanon-maintenance.yml` | `.github/ISSUE_TEMPLATE/agentcanon-maintenance.yml` | GitHub Issue Form YAML |
| `issue/eval-capture.yml` | `.github/ISSUE_TEMPLATE/eval-capture.yml` | GitHub Issue Form YAML |
| [pull-request/agent_canon.md](pull-request/agent_canon.md) | [.github/PULL_REQUEST_TEMPLATE/agent_canon.md](../../../.github/PULL_REQUEST_TEMPLATE/agent_canon.md) | GitHub Markdown template |

[standalone の PR checklist](../../../.github/PULL_REQUEST_TEMPLATE.md) は別用途です。
canonical source と standalone target は同時更新し、派生先に投影しません。

## 更新と検証

- source の依存header、Issue taxonomy、eval reference、PR workflow referenceを更新する。
- template / derived repo の検証は project 自身の CI（定義済みなら `make ci`）に従う。
- 変更した GitHub workflow は `actionlint` と `zizmor`、Markdown は既存の formatter/linter を直接使う。
- Maintenance Issue Form は canonical source と checked-in standalone target の
  `name:` 以下を read back し、operational field ID、required flag、表示順の一致を確認する。

## Operational current snapshot

保守 Issue は履歴全文ではなく現在の状態を記録します。

| field ID | owner |
| --- | --- |
| `current_behavior` | 具体的に何が起きたかと観測証拠 |
| `change_purpose` | 誰のどの判断・操作を可能にし、どの状態へ到達させるか |
| `work_progress` | 完了済み、作業中、branch / commit / PR / validation evidence |
| `remaining_work` | 現在未達の作業、次の owner、完了証拠 |
| `update_blocker` | blocked operation、blocker、分類、証拠、解除条件 |

この snapshot は起票時の固定 plan ではありません。branch、commit、PR、validation、
blocker が変わるたびに Issue 本文を更新します。blocker がない場合も `none` と理由を
記録し、未観測と block なしを区別します。

`remaining_work` は現在未達の差分を所有し、最終契約は `acceptance` が所有します。
`update_blocker` は現在止まっている操作と再開条件を所有し、原因の詳細分類と最終 close
condition は `failure_cause` が所有します。`work_progress` は current snapshot、
`closeout_evidence` は完了時の固定証拠です。この境界により同じ事実を複数欄へ全文複製
しません。

## Required evidence vocabulary（必要な evidence 用語）

source の変更では、`source_commit`、`template_pin`、`pr_head` を一つの identity relation
として記録し、canonical route、changed-surface validation、mutation authority、risk /
follow-up を入力します。不要な alternatives / independent review は
`not_applicable` と理由を記録します。固定の全チェック一覧、事前の Plan / route pause、
issue・memory・failure の全件 sweep、毎回の mirror、Copilot 設定レビューは必須にしません。
