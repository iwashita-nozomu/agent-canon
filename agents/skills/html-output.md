# html-output
<!--
@dependency-start
contract skill
responsibility Produces and validates browser-readable HTML artifacts; serving/publication is explicit and separate.
upstream design README.md shared skill canon index
upstream design ../../documents/design/responsibility-rationale.md HTML artifact/serving and closeout rationale
upstream design structure-planning.md optional structural-decision owner
upstream design report-writing.md reader-facing report content owner
upstream design code-visualization.md sole public visualization owner and typed projection contract
downstream implementation ../../.codex/personal/skills/html-output/SKILL.md exposes this workflow as a runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Activation

For requested HTML or browser preview, foreground the reader's task, evidence and actions; check navigation, wrapping, contrast and controls at relevant widths.

## Standard document rendering

Render Markdown with `pandoc --standalone --to=html`. For a Quarto project, use the project renderer with a unique output name.

```bash
SOURCE=reports/example.qmd
OUTPUT_DIR=/path/to/authorized-output
OUTPUT_NAME=report-unique
quarto render "$SOURCE" --to html --no-execute \
  --output-dir "$OUTPUT_DIR" --output "${OUTPUT_NAME}.html"
```

Check the rendered file, links, assets and requested interactions. Embed
resources for single-file delivery. Enable code execution, serving or
network publication only when explicitly requested and authorized. Confirm
the delivered path or preview URL and material limitations.
