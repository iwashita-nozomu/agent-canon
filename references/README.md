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

- [Technology bibliography](agent-canon-technology-bibliography.md)
- [GPT-5.6 ベンチマークと適用範囲](gpt-5.6-benchmark-policy-status.md)
- [Workflow references](../agents/workflows/workflow-references.md)

Record each used source once: URL/DOI, date, supported claim, limits,
adoption/exclusion and artifact retention decision. Reuse existing notes.

## Source Passages

Material claims need a retrievable version/date and page, section, paragraph,
line range or timestamp. For OCR locators, identify the artifact and extraction.
Abstract-only access does not verify full-text support. Use brief original
excerpts only as permitted; label translations, summaries and interpretations.
Text matches are not support by themselves. Follow source rights and destination
visibility for any retained text.

## DOI Metadata Lookup

For a known DOI, use the host's existing route:

```bash
bash tools/analysis/documents/literature_metadata.sh "10.1234/example.doi" \
  > /tmp/example.csl.json 2> /tmp/example.provenance.md
```

Default DOI content negotiation chooses the agency. Use `--provider crossref`
only for known Crossref DOI and intended REST lookup; DataCite is not returned.
The host sends the CSL JSON Accept header with curl, returns unmodified stdout
and route/DOI/URL/time stderr, and does not fetch full text, discover, cache or
change runtime networking. Discard stdout on nonzero exit.

Record checked identity and retrieval in the source note; raw JSON is optional
and metadata is not claim evidence. See [Crossref negotiation](https://www.crossref.org/documentation/retrieve-metadata/content-negotiation/)
and [REST API](https://www.crossref.org/documentation/retrieve-metadata/rest-api/)
(accessed 2026-12-17).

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
