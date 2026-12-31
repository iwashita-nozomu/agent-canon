# empirical-prompt-tuning
<!--
@dependency-start
contract skill
responsibility Improves reusable agent instructions through fresh empirical evaluation and fixed-point iteration.
upstream design ./README.md shared public skill canon
upstream implementation ./catalog.yaml public skill identity, discovery, and commands
upstream implementation ./skill-dependencies.yaml prerequisites and routing relations
upstream design ../../documents/design/responsibility-rationale.md evidence-based instruction revision
upstream design ./research-workflow.md selection and final evaluation boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs generated runtime discovery shim
@dependency-end
-->

## Workflow

実際の依頼と結果を照合し、不要な動作を誘う記述を[削除・統合](refactor-loop.md#削減の判断)します。

再評価では同条件の依頼で、判断を左右する操作と成果を比べます。自動選択を調べるときはスキル名を伏せます。[汎化](research-workflow.md#selection-and-final-evaluation)や[費用](tokens.md)を論じる場合はその根拠を示します。

## Scenario Packet

Give the evaluator the task, source and allowed dependencies. Keep the expected
answer separate. The [role contract](../canonical/CODEX_SUBAGENTS.md) governs
`skill_evaluator`. Distinguish artifact inspection, observed execution and
synthetic [native fixture tests](../../eval/definitions/README.md#reader-map).

## Candidate instruction iteration

再試行は、判断を変えうる原因を切り分けるときに行います。
