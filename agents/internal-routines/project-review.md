# project-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents project-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

構成・文書・スキル・ツール・運用の責務とずれを横断確認します。

## Use When

全体の棚卸し、大きな統合、重複・未参照資産・運用のずれを調べるとき。

## Core References

- [agents/internal-routines/comprehensive-review.md](comprehensive-review.md)
- [agents/internal-routines/project-health.md](project-health.md)
- [documents/conventions/REVIEW_PROCESS.md](../../documents/conventions/REVIEW_PROCESS.md)
- [documents/codex/AGENTS_COORDINATION.md](../../documents/codex/AGENTS_COORDINATION.md)
- [documents/conventions/coding-conventions-project.md](../../documents/conventions/coding-conventions-project.md)

## Expected Outcome

正本とずれ、範囲、根拠を示し、`fix now`、`follow-up`、`delete-ok` に分けます。

## Review scope

依頼範囲で入口と正本、古い参照、運用上のずれを調べます。兆候と変更箇所から確認方法を選び、作業ツリーが論点なら Git の実状態を見ます。全体チェックは [comprehensive-review](comprehensive-review.md) に委ねます。

## Boundary

局所差分は [change-review](../skills/change-review.md)。Python 静的解析は `python-review`、native build・所有権は `cpp-review`、実験結果・報告は [critical-review](critical-review.md) と [report-review](report-review.md)。
