# References
<!--
@dependency-start
contract reference
responsibility Indexes AgentCanon reference material used by workflows, reviews, and research notes.
upstream design ../agents/workflows/workflow-references.md cites workflow-level sources
downstream design agent-canon-technology-bibliography.md catalogs implementation/runtime technical sources
downstream design gpt-5.6-benchmark-report-ja.md records the dated GPT-5.6 model-family benchmark and routing study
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
- [GPT-5.6 benchmark and routing study](gpt-5.6-benchmark-report-ja.md)
  records the dated Japanese benchmark interpretation and heterogeneous
  multi-agent routing proposal.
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

When a DOI is already known and bibliographic identification is useful, run this
lookup from the host shell. By default, it uses DOI Foundation content
negotiation, which selects the registration agency for the DOI, and requests
CSL JSON:

```bash
bash tools/analysis/documents/literature_metadata.sh "10.1234/example.doi" \
  > /tmp/example.csl.json 2> /tmp/example.provenance.md
```

Use `--provider crossref` only when the DOI is known to be registered with
Crossref and the Crossref REST API is the intended source:

```bash
bash tools/analysis/documents/literature_metadata.sh --provider crossref "10.1234/example.doi" \
  > /tmp/example.csl.json 2> /tmp/example.provenance.md
```

The host shell is the network caller for this command; it does not change the
shared tool runtime's network configuration. It sends the DOI to the selected
provider with `Accept: application/vnd.citationstyles.csl+json`, writes response
bytes unchanged to stdout, and writes the selected route, DOI, request URL, and
retrieval time to stderr. It uses the host's existing `curl`; it does not perform
broader discovery, maintain a cache, or fetch full text. A nonzero exit means
retrieval failed; discard any response bytes already written to stdout.

Keep the raw response only when it helps the research record. Otherwise record
the source URL, retrieval time, and source identity check in the existing
Markdown source note; do not create an artifact for every lookup. Metadata is a
source identity aid, not evidence for a publication's claims. Crossref documents
that the DOI resolver selects among registration agencies and that its own
REST endpoint does not return a DataCite-registered DOI; see [Crossref content
negotiation](https://www.crossref.org/documentation/retrieve-metadata/content-negotiation/)
and the [Crossref REST API](https://www.crossref.org/documentation/retrieve-metadata/rest-api/)
(accessed 2026-12-17). Verify the identity against the publication before use.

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
