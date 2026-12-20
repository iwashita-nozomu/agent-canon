# Codex Bootstrap

<!--
@dependency-start
contract agent-runtime
responsibility Owns selected run bootstrap, goal state, and adaptive context materialization.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
@dependency-end
-->

Use [Codex Workflow](CODEX_WORKFLOW.md) to select the current phase.

## Codex Goal Session State

goal 機能の明示依頼時だけ、合意した目的・完了条件をセッションに設定します。差分と会話で範囲・次の操作を継承し、権限・完了は [共通指示](../../ROOT_AGENTS.md#always-on-boundary) に従います。

## Token Observation And Adaptive Materialization

削減依頼、重複読込・判断、大きな出力、再試行には [トークン計測の正本](../skills/tokens.md) を使います。設定から始め、再分類・役割変更は実測に基づけます。重複や判断に不要な文脈だけを除き、要求・責務・追跡に必要な情報は残します。

担当の子は一人から始め、異なる入力・レビュー論点・出力判断がある場合に専門家を追加します。実装は `worker` が既定、`spark_worker` は typed parent packet でのみ選択。担当・パス・確認範囲が明示され、typed route が求める書込可能な子で完了してよい場合があります。

既存のセッション比較・役割 Eval・実行ダッシュボードで効果を照合します。変更後の実測がなければ `missing` とし、役割数の減少で代用しません。

## 4. Run Context

協調や再開には [Codex の協調手順](../COMMUNICATION_PROTOCOL.md#native-collaboration) を使います。
role は [task catalog](../task_catalog.yaml) の選択済み workflow から決め、委譲する場合は
[subagent-bootstrap](../skills/subagent-bootstrap.md#launch-and-handoff) に従います。
