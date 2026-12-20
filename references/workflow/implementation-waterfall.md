# Implementation Waterfall Literature Note
<!--
@dependency-start
contract workflow
responsibility Documents Implementation Waterfall Literature Note for agent workflow canon.
upstream design ../../agents/workflows/workflow-references.md workflow reference index
downstream design ../../agents/skills/codex-task-workflow.md task execution owner
@dependency-end
-->

## 対象

2026-04-07 の調査。要件・設計・実装・レビューを、探索全体ではなく repository
へ持ち帰る一つの変更に適用する案を検討した。運用の正本は
[実装 workflow](../../agents/skills/codex-task-workflow.md)。個別実験と runtime prompt は対象外。

## 出典と採用した判断

| 出典 | 読み取ったこと |
| --- | --- |
| Royce (1970), Managing the Development of Large Software Systems | 要件→分析→設計→実装→テスト→運用。単方向は危険で、先行設計・記録・pilot・テスト計画を重視。 |
| NASA Systems Engineering Handbook Rev 2 (2017) | 期待と技術要件、論理分解と設計、実装・統合・検証・妥当性確認・移行を分ける。 |
| NIST SP 800-218 (2022) と 800-218A (2024) | 方式によらず security を統合し、AI 固有リスクも lifecycle 全体で扱う。 |
| SEBoK Sequential Development Approach / Technical Reviews and Audits | 大規模・安全重要・複数組織で段階制が有用。初期反復を残し、各段階の readiness は技術レビューで判断。 |
| Google Engineering Practices / NASA Software Engineering Handbook | 局所整合、関連文書の更新、既存資産の再利用をレビューする。 |

要件と設計、検証と移行を区別します。研究探索や初期反復は止めず、変更単位で適用。
Large Delivery は chunk ごと、環境変更では rollout/rollback を確認します。
専用 security review と定型 handoff の要否は未決です。
