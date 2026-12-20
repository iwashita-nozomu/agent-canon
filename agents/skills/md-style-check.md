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

Use the [shared Markdown tools](../../documents/design/formatting.md#markdown-execution)
to format and check changed files. Validate headings, links, math and Mermaid
in the [target renderer](../../documents/design/formatting.md#github-rendering).
For an equation that Pandoc's MathML writer cannot render, try the shared
KaTeX command. Inspect the hosted preview for GitHub-specific behavior.
Report the renderer and any remaining gap.
