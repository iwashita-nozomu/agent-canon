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
downstream implementation ../../../tools/runtime/dispatch/agent-canon/src/github_workflow_check.rs validates GitHub workflow and PR template conventions.
@dependency-end
-->

# GitHub template source（GitHub template の正本）

standalone AgentCanon の Issue/PR 様式はここが正本です。GitHub が認識する配置と同時に更新し、
派生先の `.github` には投影しません。

## Reader Map

作成者は下表の該当様式を使い、レビュー担当者は[更新と検証](#更新と検証)で source と standalone target の一致を確認します。

## 責務

Issue Form YAML と PR Markdown の必須欄・配置・対応先を管理します。
分類、検証証拠、PR 作業手順はそれぞれの正本を参照します。

## 読者 map

Issue/PR 作成者は該当様式、保守者は source と checked-in target、派生先の保守者は自身の `.github` を確認します。

## 含む内容

| canonical source | GitHub-recognized standalone AgentCanon target | format |
| --- | --- | --- |
| `issue/config.yml` | `.github/ISSUE_TEMPLATE/config.yml` | GitHub Issue configuration YAML |
| `issue/agentcanon-maintenance.yml` | `.github/ISSUE_TEMPLATE/agentcanon-maintenance.yml` | GitHub Issue Form YAML |
| `issue/eval-capture.yml` | `.github/ISSUE_TEMPLATE/eval-capture.yml` | GitHub Issue Form YAML |
| [pull-request/agent_canon.md](pull-request/agent_canon.md) | [.github/PULL_REQUEST_TEMPLATE/agent_canon.md](../../../.github/PULL_REQUEST_TEMPLATE/agent_canon.md) | GitHub Markdown template |

[standalone の PR checklist](../../../.github/PULL_REQUEST_TEMPLATE.md) は別用途です。派生先へ投影しません。

## 更新と検証

source と対応先を同時更新します。Issue Form は両者の `name:` 以下を比較し、欄ID・必須指定・順序を確認します。
GitHub YAML・Markdown・workflow は担当の検証を使います。派生先に checker を列挙せず、
導入済みなら `make agent-canon-pr-check` から変更面を検査します。

## Operational current snapshot

[保守 Issue Form](issue/agentcanon-maintenance.yml) の欄には履歴ではなく現在の状態を記録し、
branch・commit・PR・検証・阻害要因の変化を反映します。阻害要因なしは `none` と理由を記録します。
現在の残作業と最終受入条件、現在止まっている操作と原因、途中証拠と最終証拠を区別し、全文は複写しません。

## Required evidence vocabulary（必要な evidence 用語）

source・配布先・PR head の対応と検証、変更権限、リスクは [PR 様式](pull-request/agent_canon.md)に記録します。
代案・独立レビューは実際の選択やリスクがあるときだけ。固定の全件検査や事前停止を追加しません。
