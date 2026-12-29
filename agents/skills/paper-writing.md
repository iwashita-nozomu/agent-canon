# paper-writing

<!--
@dependency-start
contract skill
responsibility Documents paper-writing for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design structure-planning.md reusable paper structure contract
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
upstream design agent-canon-bootstrap.md registered-project shared-container command route
upstream design ../../documents/contracts/quarto-html-output.toml Quarto/Pandoc provider version
@dependency-end
-->

## Procedure

Fit the [argument and figures](structure-planning.md#before-prose) to the
contribution, audience and venue. Reuse the manuscript and bibliography.
Apply [academic writing](academic-writing.md) to evidence and notation.
Connect prior work, assumptions, reproducible methods and
[results](report-writing.md#numerical-and-runtime-results) to the claim.
When evidence changes, reconcile the abstract, conclusions and limitations.
Use the installed [ML paper skill](https://github.com/Orchestra-Research/AI-Research-SKILLs/blob/main/20-ml-paper-writing/ml-paper-writing/SKILL.md) for relevant venue-specific guidance.

## Citation rendering

Use the author's bibliography, CSL style and Pandoc citation keys.
Use Pandoc directly in the project's environment.

``` bash
# Choose a new output filename for each render.
OUTPUT=/path/to/authorized-output/paper.html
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
