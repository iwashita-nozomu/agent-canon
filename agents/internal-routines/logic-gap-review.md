# logic-gap-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents logic-gap-review for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../skills/prose-reasoning-graph.md claim support and source-based reasoning review
@dependency-end
-->


## Purpose

主張が定義、仮定、引用、観測、導出から成立するかを確認します。

## Use When

論文や方法ノートで結果から解釈への飛躍や暗黙の仮定が疑わしいとき。

## Core References

- [agents/skills/academic-writing.md](../skills/academic-writing.md)
- [agents/internal-routines/critical-review.md](critical-review.md)
- [documents/conventions/REVIEW_PROCESS.md](../../documents/conventions/REVIEW_PROCESS.md)

## Review criteria

反証や別解釈で結論が変わるなら、該当の主張・仮定・根拠の範囲を示します。診断は本文で照合します。

## Boundary

定義順は [notation-definition-review](notation-definition-review.md)、章構成は `document_flow_reviewer`。
