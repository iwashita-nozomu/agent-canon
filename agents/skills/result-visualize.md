# result-visualize
<!--
@dependency-start
contract skill
responsibility Defines reusable result-visualization design for this repository.
upstream design ../canonical/ARTIFACT_PLACEMENT.md raw/summary artifact boundary
upstream design catalog.yaml upstream registry for this public skill
upstream design report-writing.md interpretation and narrative projection
upstream design html-output.md reader-facing rendering and viewport constraints
upstream design structure-planning.md first-figure and section planning
upstream design result-artifact-writeout.md artifact placement and manifest discipline
upstream design ../../documents/experiments/experiment-report-style.md reader-facing evidence quality
downstream implementation ../../.codex/personal/skills/result-visualize/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Figure Contract

Start with the question the reader needs answered. Identify the source run,
population, formula, units and denominator. Account for missing or failed
cases. Use comparable axes and scales, and show variability when it affects
interpretation. Check plotted values against the source and inspect the render
for clipped labels or hidden series.

## Chart Families

Prefer a graph for a trend, distribution or infrequent comparison. Use a table
for exact lookup and prose for a single value.

- Ordered change: line or interval plot.
- Distribution: histogram, ECDF or quantile bands.
- Relationship: paired scatter or difference plot, hexbin for dense samples.
- Matrix or status over cases and time: heatmap with a distinct missing state.

Use [code visualization](code-visualization.md) for structure and flow.

## Native Vega-Lite Rendering

Pass the project-relative specification and local data to the native Vega-Lite CLI. Supply the values
used in the claim from the owning computation. Use a fresh output path and
retain converter diagnostics on failure.

```bash
OUTPUT=/path/to/authorized-output/<figure-id>.svg
vl-convert vl2svg --input "$SPEC" --output "$OUTPUT" --vl-version 6.1
```
