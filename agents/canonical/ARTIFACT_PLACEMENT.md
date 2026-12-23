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

利用者と更新担当から既存の正本・保存先を選び、説明を複製しません。

- 仕様・根拠は担当 `documents/`、手順・スキル・ロールは `agents/` の正本（配布入口は生成）。
- 再利用する調査は [ノート](../../documents/operations/notes-lifecycle.md)、実行結果・ログ・報告は [成果物](../skills/result-artifact-writeout.md)、経過・未決は会話・Issue・PR。
- 実験コードと結果は [同じ変更で管理](../skills/retention.md)。非公開原文、認証情報、個人設定は許可先のみ。引継ぎは判断に必要な抜粋と所在。
