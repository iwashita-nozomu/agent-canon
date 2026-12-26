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

実際の依頼と結果から、判断を誤った原因を特定します。既存の指示を[省いた場合の影響](refactor-loop.md#削減の判断)から見直し、同じ判断を求める指示は担当箇所にまとめます。共通化は同じ根拠が当てはまる範囲に限り、入力・権限・データの保護を維持します。

挙動の変化を評価する場合は、同じ依頼・モデル・権限で変更前後を比べます。問題が起きた例と、その制約が不要な例で実際の操作と成果物を確認します。自動選択を調べる場合はスキル名を伏せます。[汎化](research-workflow.md#selection-and-final-evaluation)や[費用](tokens.md)の主張には対応する根拠を使います。

## Scenario Packet

Give the evaluator the task, source and allowed dependencies. Keep the expected
answer separate. The [role contract](../canonical/CODEX_SUBAGENTS.md) governs
`skill_evaluator`. Distinguish artifact inspection, observed execution and
synthetic [native fixture tests](../../eval/definitions/README.md#reader-map).

## Candidate instruction iteration

結果から新しい原因が分かったときに、該当箇所を修正します。判断を変える根拠が増えない場合は、評価方法や前提を見直します。
