# subagent-bootstrap

<!--
@dependency-start
contract skill
responsibility Launches selected child handoffs and durable coordination without duplicating role policy.
upstream design ../task_catalog.yaml workflow and role guidance
upstream design ../canonical/CODEX_SUBAGENTS.md role, authority, and lifecycle policy
upstream design ./agent-orchestration.md current-agent default and delegation selection
upstream design ../COMMUNICATION_PROTOCOL.md handoff and context boundary
upstream design ./direct-luna-communication.md selected Luna runtime exchange
upstream design ../internal-routines/subagent-startup.md selected private startup route
upstream design ./repository-topic-clone.md prepared writer checkout
downstream design ../../.codex/personal/skills/subagent-bootstrap/SKILL.md runtime discovery adapter
@dependency-end
-->

## Launch and Handoff

[委譲の選択](agent-orchestration.md#delegation-selection)、[役割](../canonical/CODEX_SUBAGENTS.md)、native [handoff](../COMMUNICATION_PROTOCOL.md#handoff-packet)を使います。書込先と範囲は handoff の条件に従い、Luna は [固有設定](direct-luna-communication.md)。

## Reuse and Parallel Work

担当・文脈・権限・検証が合えば再利用し、独立レビューや不適合なら別の子へ。並行書込は checkout とパスを分離、共有 checkout は逐次。

## Subagent Return Investigation

結果を割当と照合。タイムアウトでも状態・差分を保ち、引き取り前に担当・権限・根拠を確認します。
