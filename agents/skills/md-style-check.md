# md-style-check

<!--
@dependency-start
contract skill
responsibility Documents md-style-check for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../ROOT_AGENTS.md shared post-edit formatting boundary
upstream design ../../documents/design/formatting.md final edited and validated content correspondence
upstream design code-visualization.md sole public visualization owner and typed projection contract
upstream design report-writing.md report evidence and optional structure boundary
upstream design structure-planning.md actual structural decision owner
upstream design ../../documents/runtime/runtime-profiles-and-check-matrix.md responsibility-owned validation selection
downstream implementation ../../tests/tools/test_fix_mermaid.py tests native Mermaid syntax checks
@dependency-end
-->

## Procedure

Format and validate changed files with [shared Markdown tools](../../documents/design/formatting.md#markdown-execution); check headings, links, math and Mermaid in the [target renderer](../../documents/design/formatting.md#github-rendering).
Use shared KaTeX when Pandoc MathML fails, and hosted preview for GitHub-specific issues. Report renderer and gaps.
