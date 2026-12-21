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

## Optional PDF / HTML Materialization

For a material claim, a retrievable source URL and passage locator in the
existing note are usually enough. Materialize PDF or HTML only when retaining
extracted source text is requested or materially helps later work, and the
source and destination permissions allow it. Do not capture every page or
download every consulted source by default.

When materialization is useful, use the existing tool:

```bash
AGENT_CANON_PARENT_ROOT=/abs/path/to/parent-repository \
agent-canon reference-materializer --root /abs/path/to/parent-repository \
  --url "https://example.com/source.pdf" \
  --input /path/to/downloaded-source.pdf
```

AgentCanon extracts HTML titles and text with the Rust
[html5gum tokenizer](https://docs.rs/html5gum/0.9.2/html5gum/).
PDF extraction uses `pypdf` through the
[provider](../tools/runtime/python-provider/README.md) and supports
`pdftotext`.

`AGENT_CANON_PARENT_ROOT` must name the authenticated Git repository that owns
the reference output. The materializer has no source-checkout or `$HOME`
fallback: without this explicit parent capability it fails before creating a
file. Runtime logs, temporary downloads, and extracted intermediates remain in
the external runtime root; only the requested Markdown source record is
published into the parent-owned `references/` tree.

The output is a Markdown file under `references/external/` with source URL,
kind, retrieval time, content hash, extraction method, and extracted text. HTML
sources are acceptable when they carry the same source material as the PDF.
Source recording uses the existing Markdown source note; a URL-capture hook is
not required. Keep only the passage and artifact detail needed to support the
claim and reproduce the selected extraction.
