# citation-evidence-review
<!--
@dependency-start
contract agent-runtime
responsibility Documents citation-evidence-review for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../skills/prose-reasoning-graph.md prose graph citation/evidence diagnostic overlay
@dependency-end
-->


## Purpose

学術的な主張と引用・図表・導出・結果の対応を確認します。

## Use When

出典の強さや証拠との対応を独立に点検するとき。新たな調査は [literature-survey](../skills/literature-survey.md)。

## Core References

- [agents/skills/paper-writing.md](../skills/paper-writing.md)
- [agents/skills/academic-writing.md](../skills/academic-writing.md)
- [documents/conventions/REVIEW_PROCESS.md](../../documents/conventions/REVIEW_PROCESS.md)
- [templates/agents/citation_evidence_review.md](../../templates/agents/citation_evidence_review.md)

## Checklist

各主要主張から証拠をたどり、引用不足や原文が支持しない断定を指摘します。`proves`、`suggests` など表現の強さを証拠に合わせます。診断の unsupported claim と evidence edge は本文と照合する候補に留め、出典不一致・証拠不足・表記を分けます。

## Boundary

構成は `document_flow_reviewer`、用語・単位・添字は [notation-definition-review](notation-definition-review.md)、暗黙の仮定と飛躍は [logic-gap-review](logic-gap-review.md)。
