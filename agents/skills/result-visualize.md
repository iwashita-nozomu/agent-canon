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

問いに対応する量を原結果と照合し、同じ尺度で比較できる図にします。解釈に必要な単位やばらつき、欠測を見える形にします。

## Chart Families

Prefer figures for trends and distributions, tables for exact lookup, and prose for a single value. Use [code visualization](code-visualization.md) for structure and flow.

## Native Vega-Lite Rendering

Pass the project-relative specification and local data to the native Vega-Lite CLI. Supply the values
used in the claim from the owning computation. Use a fresh output path and
retain converter diagnostics on failure.

```bash
OUTPUT=/path/to/authorized-output/<figure-id>.svg
vl-convert vl2svg --input "$SPEC" --output "$OUTPUT" --vl-version 6.1
```
