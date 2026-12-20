# paper-writing

<!--
@dependency-start
contract skill
responsibility Documents paper-writing for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable paper structure contract
upstream design prose-reasoning-graph.md prose graph diagnostics and rewrite handoff overlay
upstream design agent-canon-bootstrap.md registered-project shared-container command route
upstream design ../../documents/contracts/quarto-html-output.toml Quarto/Pandoc provider version
@dependency-end
-->

## Procedure

Establish the contribution and audience. Follow [academic-writing](academic-writing.md)
for assumptions, notation, evidence and AI disclosure. Plan sections and figures
before drafting. Reuse the existing manuscript and bibliography.

- The abstract connects the question, method, main result and implication.
- The introduction and related work explain the gap and prior claims.
- Methods describe the assumptions, derivation and reproducible setup.
- Results present [numerical findings before runtime findings](report-writing.md#numerical-and-runtime-results).
- Discussion explains the findings, limitations and scope of the conclusion.

Review the manuscript against its sources and figures. Repair gaps in the
argument before line editing. Recheck the abstract and conclusions after
substantive changes. For venue-specific guidance, use an installed
[ML paper writing skill](https://github.com/Orchestra-Research/AI-Research-SKILLs/blob/main/20-ml-paper-writing/ml-paper-writing/SKILL.md)
when relevant to the requested section.

## Citation rendering

Use the author's bibliography, CSL style and Pandoc citation keys.
Run Quarto's Pandoc in the [shared runtime](agent-canon-bootstrap.md).

``` bash
# Choose a new output filename for each render.
OUTPUT=/var/lib/agent-canon/runtime/tool-output/paper.html
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$PROJECT_ROOT" quarto -- \
  pandoc "$MANUSCRIPT" \
  --citeproc \
  --bibliography "$BIBLIOGRAPHY" \
  --csl "$CSL_STYLE" \
  --to "$FORMAT" \
  --standalone \
  --output "$OUTPUT" \
  --fail-if-warnings
```

Resolve citeproc warnings and missing keys before delivery. Check the cited
passage against the claim. Use [literature-survey](literature-survey.md)
when the evidence requires a new source.
