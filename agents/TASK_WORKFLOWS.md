<!--
@dependency-start
contract workflow
responsibility Documents Agent Task Workflows for this repository.
upstream design ../README.md purpose-specific repository entrypoints.
upstream design ../documents/runtime/runtime-profiles-and-check-matrix.md runtime profile and validation routing policy.
upstream implementation task_catalog.yaml workflow family defaults.
upstream implementation ../.codex/config.toml registered roles and descriptions.
upstream design canonical/CODEX_SUBAGENTS.md subagent role contract.
downstream design skills/codex-task-workflow.md implementation stage and closeout flow.
@dependency-end
-->

# Agent Task Workflows

## Reader Map

ワークフロー・役割・スキルの選択は [Codex Routing](canonical/CODEX_ROUTING.md)、進行中の段階は [Codex Workflow](canonical/CODEX_WORKFLOW.md)。

## Workflow Contract Owners

[task catalog](task_catalog.yaml) は作業の種類と担当スキルを示します。担当範囲は [Codex での役割定義](../.codex/config.toml)、権限は利用者の許可と実行環境に従います。

実装・終結は [task workflow](skills/codex-task-workflow.md) と [completion](canonical/CODEX_COMPLETION.md) が正本。失敗時は [validation-failure-response](../documents/runtime/runtime-profiles-and-check-matrix.md#validation-failure-response) を参照します。

## Native Coordination

[Native collaboration と手渡しの要件](COMMUNICATION_PROTOCOL.md#native-collaboration)を使います。

## Design Artifact Shape

設計の判断は既存の仕様や設計書にまとめ、引き継ぎには該当箇所を示します。専用の成果物は依頼や対象プロジェクトの契約で求められるものに限ります。

## Workflow Family Reader Paths

作業に対応する `tasks[].skill` または `workflow_families[].skill` から担当スキルを選びます。複数の成果を求められた場合は各成果を扱い、共通する作業は一度にまとめます。

## Actual Route Evidence

実際の実行と成果は、ツールの出力や成果物から確認します。
