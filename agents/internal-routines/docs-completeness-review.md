# docs-completeness-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents docs-completeness-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

対象読者の作業や判断に必要な情報が揃うか確認します。

## Use When

README、設計、手順書の不足や実装変更への追従を確認するとき。

## Core References

- [documents/conventions/coding-conventions-project.md](../../documents/conventions/coding-conventions-project.md)
- [documents/README.md](../../documents/README.md)
- [agents/internal-routines/docs-consistency-review.md](docs-consistency-review.md)
- [agents/skills/md-style-check.md](../skills/md-style-check.md)

## Review criteria

説明には判断根拠と参照先、手順には必要な入力と結果があるか確認し、欠落の影響と補う正本を示します。

## Boundary

体裁は [md-style-check](../skills/md-style-check.md)、文書間の矛盾や古い参照は [docs-consistency-review](docs-consistency-review.md)。
