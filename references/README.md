# References
<!--
@dependency-start
contract reference
responsibility Indexes AgentCanon reference material used by workflows, reviews, and research notes.
upstream design ../agents/workflows/workflow-references.md cites workflow-level sources
downstream design agent-canon-technology-bibliography.md catalogs implementation/runtime technical sources
downstream design gpt-5.6-benchmark-policy-status.md distinguishes benchmark evidence and current policy
downstream design ../documents/experiments/experiment-critical-review.md points reviewers to reference context
downstream design ../documents/experiments/experiment-report-style.md points report authors to reference context
@dependency-end
-->

This directory indexes durable reference material that supports AgentCanon
workflow, review, and research guidance. For a material claim, keep a durable
source URL and passage locator in an existing Markdown source note. Add a new
reference file only when it materially helps preserve or reuse the source record;
consulting a PDF or HTML page does not require copying or materializing it.

Use [agents/workflows/workflow-references.md](../agents/workflows/workflow-references.md) for workflow-level bibliography
and source notes. Put large external artifacts outside the tracked tree unless a
task explicitly requires a small, redistributable reference file.

Before adding a new source note, search the existing `references/`, `documents/notes/`,
`documents/`, and topic reports for the same title, DOI, URL, or claim. Update
or cite the existing note when one exists.

## Indexes

- [AgentCanon Technology Bibliography](agent-canon-technology-bibliography.md)
  maps implementation and runtime surfaces to consulted technical sources.
- [GPT-5.6 ベンチマークの適用範囲](gpt-5.6-benchmark-policy-status.md)
  から、過去の調査と現行規約を区別して参照できます。
- [Workflow references](../agents/workflows/workflow-references.md) indexes
  workflow, review, research, and reporting sources.

When a task uses an external source in an answer, report, design, benchmark, or
workflow rule, record it once in an existing durable source note. At minimum record URL or DOI,
access date, the claim used, known limitations, adoption or exclusion decision,
and whether a downloaded artifact was retained or intentionally left outside the
tracked tree.

## Source Passages

For each material claim used, record a retrievable passage in the existing source
note: source version/access date and page, section, paragraph, line range, or
timestamp as applicable. For extracted PDF/OCR line numbers, identify the retained
artifact and extraction method so a reader can relate them to the original.
For example, a claim may point to a paper's version 2, section 3, page 7, with
the relevant assumption beside it. If only an abstract is accessible, keep
full-text support unverified.

Keep a short original excerpt when permitted and useful for finding or checking
the passage. Preserve its wording; label translations, summaries, and
interpretations. Record enough context to assess support and limitations.
Text matching alone establishes neither context nor support for a claim.
Full-text retention and sharing follow the source's permissions and the
destination's visibility; a locator and a permitted short excerpt may suffice.

## DOI Metadata Lookup

For a known, bare public DOI (begins with `10.`, has a suffix, no whitespace),
use the host's curl and jq. DOI content negotiation selects the registration agency.

```bash
doi='10.1234/example.doi'
encoded=$(jq -ner --arg doi "$doi" '$doi | split("/") | map(@uri) | join("/")')
url="https://doi.org/$encoded"
curl --fail --location --silent --show-error --path-as-is \
  --connect-timeout 10 --max-time 60 --proto '=https' --proto-redir '=https' \
  --header 'Accept: application/vnd.citationstyles.csl+json' "$url"
```

Only for a DOI known to be registered with Crossref and an intended REST
lookup, set `url="https://api.crossref.org/v1/works/$encoded/transform"` instead.
Discard response bytes on a nonzero exit; failure does not establish that a
publication is absent. Record the verified identity, request URL and UTC
retrieval time in the existing source note when used. Raw JSON is optional and
metadata is not evidence of a publication's claims. See [Crossref's DOI
negotiation guide](https://www.crossref.org/documentation/retrieve-metadata/content-negotiation/).

## Optional PDF / HTML extraction

Use the existing note and a passage locator by default. If authorized
extraction helps locate the passage, use a previously obtained local file.
Keep source and generated text in an approved external, task-owned directory;
select a new output path rather than overwriting an existing record.

```bash
# From the approved external work directory:
pdftotext -layout source.pdf source.pdf.txt
pandoc --sandbox --from=html --to=plain source.html --output=source.html.txt
sha256sum source.pdf    # or source.html, when recording a reproducible extract
```

Use the command that matches the actual input. PDF text extraction needs
Poppler's `pdftotext`; for scanned pages or failed extraction record the
limitation and check the original passage rather than citing empty output.
Pandoc reads the local HTML without rendering it as an interactive web page.

Review the result against the original. If retention is authorized, record
the URL, retrieval time, format, source SHA-256, extraction method/version and
passage locator in the existing parent-owned note. Keep only permitted excerpts,
not whole extracted documents or raw research outputs. No command automatically
fetches a URL, publishes to GitHub, or writes into the source tree. Existing
reference records retain their original provenance.
