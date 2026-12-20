# Historical Workflow Monitoring

Historical schema for explicit Eval. Do not create this file for new tasks.
<!--
@dependency-start
contract workflow
responsibility Documents historical monitoring fields consumed by explicit run evaluation.
upstream design ../../agents/canonical/CODEX_WORKFLOW.md defines staged workflow and closeout gates
upstream design ../../agents/skills/agent-learning.md defines feedback and self-improvement capture
upstream design ../../eval/definitions/README.md defines observable behavior evidence
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/run_evaluation.rs evaluates monitoring evidence
@dependency-end
-->

- Run ID: {{RUN_ID}}
- Task: {{TASK}}
- Owner: {{OWNER}}
- Created At (UTC): {{CREATED_AT}}

{{>reader_map}}

## Signals（signal）

- failure-cause classification:
- conflict intent / preserved user or design clause:
- unexpected action report and parent handoff:
- cleanup/materialization readback:

## Behavior Events（behavior event）

## Actual Tool And Agent Results（実際の tool / agent 結果）

<!-- 想定経路は担当文書・スキル、実績は behavior events と native results から確認します。manifest や monitor row だけで実行・完了を推定せず、経路差だけで失敗としません。 -->

## Tool Warnings（tool warning）

- tool_warnings_status: pending

## Interventions（介入）

## Improvement Decisions（改善判断）

- skill_improvement_decision: pending
- config_improvement_decision: pending
- workflow_improvement_decision: pending
- knowledge_learning_decision: pending
