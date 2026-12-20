# `agent-canon extract-docx`

Convert one authorized local DOCX into a new or empty directory:

```bash
tools/bin/agent-canon extract-docx <source.docx> --output-dir <new-or-empty-directory>
```

Bundle: verified private `source/<name>.docx`, searchable `extracted.md` (paragraphs, tables, math, break/field text), validated ZIP members under `raw/`, and SHA-256/member sizes/paths in `manifest.json`. DOCX/raw XML remain authoritative for layout, figures and editable equations.

Read and snapshot the selected source once by stable file capability; reject observed source mutation. ZIP names use UTF-8 flag or CP437 plus ZipInfo-compatible NUL truncation, slash/dot normalization, and Unicode 15 NFC/case-fold identity. Reject absolute/traversal/symlink/duplicate/file-parent conflicts and missing/non-file `word/document.xml`; supported methods: stored, deflate, BZIP2, LZMA. Pinned safe Expat is qualified on the frozen 20-case ElementTree corpus, preserves internal entities/default attributes, and rejects external resources; no general XML equivalence claim.

Write via capability for the canonical output parent; publish private staging only after exact source/member/manifest readback. Failure leaves absent/empty output unchanged. Never publish over a nonempty destination or final symlink. No network fetch or access bypass.
