# document-canon-cleanup
<!--
@dependency-start
contract skill
responsibility Documents document-canon cleanup workflow for this repository.
upstream design README.md shared skill canon
upstream design ../canonical/CODEX_WORKFLOW.md shared workflow contract
downstream implementation ../../.codex/personal/skills/document-canon-cleanup/SKILL.md exposes runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/structured_analysis.rs canonical document inventory implementation
@dependency-end
-->

## Cleanup Route

Trace the claims in each document to their sources and consumers.
Use `agent-canon structured-analysis document-inventory --root .` to find
candidate duplicates and stale names. Confirm overlap from content and
ownership. Combine shared guidance at the source and link to it from each
distinct context.

Keep historical evidence and generated results with their storage owner.
Preserve useful rationale and update inbound links when moving or deleting
content. Use [structure planning](structure-planning.md) where the audience
or responsibility changes and [Markdown checks](md-style-check.md) for
rendering and links.
