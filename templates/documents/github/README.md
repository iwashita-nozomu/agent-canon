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

# GitHub のテンプレート

## Reader Map

このディレクトリが正本です。派生リポジトリは自分の様式を管理します。

## 更新と検証

| 正本 | GitHub が使うファイル |
| --- | --- |
| [設定](issue/config.yml) | [.github/ISSUE_TEMPLATE/config.yml](../../../.github/ISSUE_TEMPLATE/config.yml) |
| [保守](issue/agentcanon-maintenance.yml) | [.github/ISSUE_TEMPLATE/agentcanon-maintenance.yml](../../../.github/ISSUE_TEMPLATE/agentcanon-maintenance.yml) |
| [Eval](issue/eval-capture.yml) | [.github/ISSUE_TEMPLATE/eval-capture.yml](../../../.github/ISSUE_TEMPLATE/eval-capture.yml) |
| [PR](pull-request/agent_canon.md) | [既定](../../../.github/PULL_REQUEST_TEMPLATE.md)と[指定用](../../../.github/PULL_REQUEST_TEMPLATE/agent_canon.md) |

同じ変更で正本と配布先の本文を揃えます。分類は[ラベルの定義](../../../documents/operations/issue-label-taxonomy.md)を参照します。
