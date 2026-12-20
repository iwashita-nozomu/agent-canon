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

Define the contribution and audience; reuse the manuscript and bibliography.
Use [academic-writing](academic-writing.md) for evidence and notation, and
[structure planning](structure-planning.md#before-prose) for the argument and figures.

- Abstract: question, method, main result and implication.
- Introduction and related work: gap and prior claims.
- Methods: assumptions, derivation and reproducible setup.
- Results: [numerical findings, then runtime](report-writing.md#numerical-and-runtime-results).
- Discussion: interpretation, limitations and scope.

Fix argument gaps before line edits, then recheck the abstract and conclusions.
Use the installed [ML paper skill](https://github.com/Orchestra-Research/AI-Research-SKILLs/blob/main/20-ml-paper-writing/ml-paper-writing/SKILL.md) for relevant venue-specific guidance.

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
