# notation-definition-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents notation-definition-review for this repository.
upstream design ../canonical/skills.md skill canon registry
@dependency-end
-->


## Purpose

記号、略語、専門語、仮定、単位、添字の定義と一貫性を確認します。

## Use When

数理文書や報告で意味・表記が追いづらいとき。

## Core References

- [agents/skills/academic-writing.md](../skills/academic-writing.md)
- [agents/skills/long-form-writing.md](../skills/long-form-writing.md)
- [documents/conventions/REVIEW_PROCESS.md](../../documents/conventions/REVIEW_PROCESS.md)
- [用語と翻訳の判断](verification-result-structuring.md#terms-and-translation)

## 確認事項

[用語の正本](verification-result-structuring.md#terms-and-translation)に沿い、初出で定義し、似た記号・集合・添字を区別します。単位、範囲、型、形状、仮定を必要な箇所より前に示し、章をまたいで同じ意味を保ちます。

## Boundary

推論の飛躍は [logic-gap-review](logic-gap-review.md)、構成は `document_flow_reviewer`。
