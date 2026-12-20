# Artifact Placement
<!--
@dependency-start
contract agent-runtime
responsibility Owns placement of task artifacts and routes durable document creation to its structure owner.
upstream design ../TASK_WORKFLOWS.md workflow contract owners
upstream design ../../documents/rule/directory-structure.md document placement, responsibility split, and reader reachability
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/report_artifact_checks.rs generated artifact guard
@dependency-end
-->

## この文書の読み方

成果物を利用する人と更新する担当から置き場所を決めます。
既存の正本と保管先を優先し、同じ説明を参照元へ複製しません。

| 内容 | 置き場所 |
| --- | --- |
| 仕様、設計と根拠 | `documents/` の担当文書 |
| 手順、スキル、ロール設定 | `agents/` の正本。配布用の入口は正本から生成 |
| 再利用する調査記録 | [ノートの管理](../../documents/operations/notes-lifecycle.md) |
| 実行結果、ログ、報告 | [成果物の保存](../skills/result-artifact-writeout.md) |
| 作業の途中経過と未決事項 | 既存の会話、Issue、PR |

実験コードと結果は[保存規約](../skills/retention.md)に従って同じ変更で扱います。
非公開の原文、認証情報、個人設定は許可された環境に保ちます。
引き継ぎでは判断に必要な抜粋と元の場所を渡します。
