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

観測した挙動と依頼から、検出・指示・引継ぎ・実行のどこで原因が生じるかを確認します。各指示は変更する判断、その根拠、既存の所有側を照合し、重複する手順と根拠がない制約を削ります。現実の入力・権限・データの保護は残し、共有指示は継承先を確認します。

現行版と候補版は同じ入力・モデル・権限・成功条件で比較します。検出は通常の依頼を新規セッションで実行し、適用指示、実際のツール呼出し、成果物、近接する影響例を確認します。文章は根拠・原文の意味・順序・読みやすさ・範囲を、独立の評価者が該当箇所を示して評価します。[未使用データ](research-workflow.md#selection-and-final-evaluation)で汎化を、[トークン計測](tokens.md)で費用を扱います。

## Scenario Packet

Give the evaluator the task, source and allowed dependencies. Keep the expected
answer separate. The [role contract](../canonical/CODEX_SUBAGENTS.md) governs
`skill_evaluator`. Distinguish artifact inspection, observed execution and
synthetic [native fixture tests](../../eval/definitions/README.md#reader-map).

## Candidate instruction iteration

失敗根拠に対応する指示だけ直し、判断が変わる範囲で再確認します。親が要求と安全境界を満たす版を選択。版・結果・退行・未確認を報告し、通常の配布経路で採用を確認します。
