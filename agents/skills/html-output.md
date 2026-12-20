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
upstream environment ../../bootstrap/container/image/dependencies.toml supplies the standard Quarto renderer and offline link checker
downstream implementation ../../.codex/personal/skills/html-output/SKILL.md exposes this workflow as a runtime skill
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_headers.rs validates this adapter dependency header
@dependency-end
-->

## Activation

For requested HTML or browser preview, foreground the reader's task, evidence and actions; check navigation, wrapping, contrast and controls at relevant widths.

## Standard document rendering

Use the [shared bootstrap](agent-canon-bootstrap.md#command-shape) with
the registered project, a relative source path and a unique output name.

```bash
PROJECT_ROOT=/path/to/registered-project
SOURCE=reports/example.qmd
OUTPUT_DIR=/var/lib/agent-canon/runtime/tool-output
OUTPUT_NAME=report-unique
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$PROJECT_ROOT" quarto -- \
  inspect "$SOURCE"
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$PROJECT_ROOT" quarto -- \
  render "$SOURCE" --to html --no-execute \
  --output-dir "$OUTPUT_DIR" --output "${OUTPUT_NAME}.html"
```

Check render, links, assets and requested interactions; embed resources for single-file delivery. Code execution, serving and publication need explicit request and authorization. Confirm path/preview URL and limitations.
