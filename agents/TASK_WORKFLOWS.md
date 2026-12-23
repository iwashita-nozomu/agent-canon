<!--
@dependency-start
contract workflow
responsibility Documents Agent Task Workflows for this repository.
upstream design ../README.md purpose-specific repository entrypoints.
upstream design ../documents/runtime/runtime-profiles-and-check-matrix.md runtime profile and validation routing policy.
upstream implementation task_catalog.yaml workflow family defaults.
upstream implementation agents_config.json permanent team and role mapping.
upstream design canonical/CODEX_SUBAGENTS.md subagent role contract.
downstream design skills/codex-task-workflow.md implementation stage and closeout flow.
@dependency-end
-->

# Agent Task Workflows

## Reader Map

Workflow・役割・スキルの選択は [Codex Routing](canonical/CODEX_ROUTING.md)、進行中の段階は [Codex Workflow](canonical/CODEX_WORKFLOW.md)。

## Workflow Contract Owners

[task catalog](task_catalog.yaml) が family、役割、標準の専門家と適用順を定義し、`agents_config.json` が review pack、`.codex/agents/*.toml` が実効の役割・書込権限を持ちます。スキルは [登録表](skills/catalog.yaml) と[配布経路](canonical/skills.md#skill-paths)を参照します。

実装・終結は [task workflow](skills/codex-task-workflow.md) と [completion](canonical/CODEX_COMPLETION.md) が正本。機械判定は `tools/runtime/dispatch/agent-canon/src/report_artifact_checks.rs`、失敗時は [validation-failure-response](../documents/runtime/runtime-profiles-and-check-matrix.md#validation-failure-response) を参照します。

## Native Coordination

[Native collaboration と手渡しの要件](COMMUNICATION_PROTOCOL.md#native-collaboration)を使います。

## Design Artifact Shape

設計成果物はプロジェクトの所有先に置きます。Abstract Design Frame、Implementation Source Packet、Design Side-Effect Map、Design-To-Implementation Trace のうち選んだ資料に、前提・責務・入出力・検証根拠を記載し、パスと該当箇所を handoff で渡します。チーム台帳は不要です。

semantic delta がある場合、Implementation Source Packet に `artifact:semantic_responsibility_contract.toml` を指定します。既存テンプレートからプロジェクト側で具体化して実装前に義務を割り当て、汎用テンプレート・規約へコピーしません。

## Workflow Family Reader Paths

[task catalog](task_catalog.yaml) の `workflow_families[].id` から選択済み family の行を読みます。IssueWorker Publication の実行役は、明示された候補に対する `publisher` です。

## Actual Route Evidence

期待経路は選択済みの workflow と Skill、実際の spawn・完了・失敗は hook log と native ToolCall、照合は Eval の所有側で扱います。manifest や監視行だけから要件・完了を推定せず、経路差だけを Eval 失敗としません。

## Validation

- `agent-canon check-convention-compliance`
