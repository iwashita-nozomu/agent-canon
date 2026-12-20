<!--
@dependency-start
contract reference
responsibility Owns the complete Python-to-Rust migration scope and preservation contract for AgentCanon tools.
upstream design README.md AgentCanon documentation index
upstream design ../../CONTAINER_OPERATIONS.md consumer and shared-runtime ownership
upstream design ../../tools/catalog.yaml public commands and external provider identities
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/main.rs native command registration
downstream implementation ../../tools/bin/agent-canon stable native entrypoint
@dependency-end
-->

# Rust Agent Tool Migration

## Scope and Intent

Keep AgentCanon-owned tools in shell or Rust, including active hooks, orchestration and Eval; consumer/test Python and explicitly selected external Python providers keep their contracts. Delete unused tools and exclusive support, or port retained behavior to the native owner. Shell entrypoints preserve argv, streams and exit status. Preserve CLI/API, schema, failure/effects, mount/credentials and consumer compatibility. Do not move old Python into strings, wrappers or consumer code. A plan is not an implemented port.

## Inventory Boundaries

Discover source under `tools`, `eval`, and `.codex/hooks`. Inventory `tests` and
`templates` separately so file-extension totals cannot be mistaken for remaining
tool implementations. Ignore build/cache directories and do not follow source
symlinks. The plan inventories the current filesystem, including new source
files; it does not claim a Git snapshot or a complete Python import graph.

| Classification | Migration treatment |
| --- | --- |
| Owned Python implementation | Migrate, including uncatalogued helpers and active hooks |
| Package marker | Empty/comment/docstring-only `__init__.py`; an executable initializer remains an implementation |
| Test | Preserve behavior oracles; tests are not production tool ports |
| Template or fixture | Preserve consumer/example semantics; do not count as an AgentCanon implementation |
| Third-party source | Keep provider ownership distinct from AgentCanon orchestration |
| Source view | Record separately; do not count a symlink as another implementation |
| Native source, unverified | Native source presence alone establishes neither behavior preservation nor Python independence |
| External runtime | Preserve provider contracts; the AgentCanon adapter remains in migration scope |

Join discovered paths with `tools/catalog.yaml` IDs, including Rust command
selectors. Report owned implementations without a catalog row. Multiple command
IDs may refer to one source module; catalog rows are not module counts. Paths,
not basenames, distinguish owners such as the several `readability.py` files.

The planner does not exhaustively detect arbitrary Python execution. An absent
known marker does not establish completion. The plan always leaves overall
completion unverified; a port needs the evidence below.

The `python-algorithm-contract-check` extractor is ported to the registry
`rustpython-parser` and `rustpython-ast` 0.4.0 crates. The existing Rust file
selection, analyzer, CLI, and report schema remain the owner contract. Selected
AST features provide source locations, arbitrary-size integer literals,
expression unparse, and visitor traversal. Old/new fixture comparison remains
the acceptance oracle for CPython AST behavior.

Private feedback/knowledge storage now belongs to `private_feedback.rs`; its
packaged Python adapter and custom task monitoring writer are retired. The planner
retains its adapter-marker observation so a future reintroduced delegation is
still visible. Host archive Git/annex publication remains at its existing owner.

## Runtime and External Providers

Host `bootstrap.sh` delegates to the host shell; caller UID is passed as Docker `--user`. In the admitted resident mount, `tools/bin/agent-canon` dispatches native code. Actual container admission/identity is tested separately from source markers. Host `codex-hook` uses native event assembly, safety, spool and reporting; integration cases keep containment, privacy, append failures and ordinary editing without new role/receipt gates.

Keep consumer Python/JAX and explicitly declared providers. The native managed experiment owner preserves typed request/result to the pinned `experiment-runner-admitted` provider and the consumer `run.py`. PDF keeps `pypdf` and `pdftotext` until a replacement is agreed. The optional PyO3 provider (`tools/runtime/python-provider`, `PYO3_PYTHON`) uses safe [interpreter/object binding](https://github.com/PyO3/pyo3/blob/main/guide/src/python-from-rust.md#the-py-lifetime) for selected external modules and proof traces without binding the normal CLI to Python. Test affected public CLI and absent provider/module paths first. The surface manifest remains native by default.

A new parser/provider/filesystem capability requires investigated validation; do not weaken AST semantics, descriptor-relative writes, identity, no-follow, locks or authenticated handoffs. Native `authority`, `artifacts` and `runtime_boundary.rs` own roots, writes and external artifacts. `ParentRootAttestor::attest` validates an explicit `AttestationRequest`; child callers supply token, purpose, source/clone and marker bindings to `reattest_child`. `AGENT_CANON_SOURCE_ROOT` locates runtime source, not authenticated request authority. Parent-only writers retain their explicit request.

## Dependency Order

The planner applies these responsibility prerequisites to the discovered
remaining owners. This is an explicit family policy, not a claim that source
imports have been fully analyzed. Resolve the selected module's actual imports,
callers, and test contracts before implementation. Keep shared CLI/catalog
registration under one integration owner while implementation modules have
disjoint write sets.

| Order | Family | Required earlier families |
| --- | --- | --- |
| 0 | Independent file-surface inventory | None |
| 10 | Catalog, surface manifests, projection identities, tool-path policy | None |
| 20 | Artifact/root capabilities, authority, source identity, shared values and support | None |
| 30 | Source/dependency/search/document analysis | Catalog foundation |
| 30 | AST inventory, readability, embedded AST extractors | Authority foundation; native parser contract |
| 40 | Container and tool dispatch, execution runners | Catalog and authority foundations |
| 50 | Archive, audit logging, private feedback, lifecycle | Authority foundation and runtime execution |
| 60 | Agent workflow, packets, teams, manifest rendering, skills and templates | Catalog and authority foundations, archive/lifecycle |
| 60 | Repository checkout, Git and publication operations | Authority foundation and archive/lifecycle |
| 60 | Experiments, HLO, numerical and proof tooling | Authority foundation and runtime execution |
| 70 | Remaining validation, Eval and hook dispatch | Agent workflow, source analysis, AST analysis, archive/lifecycle |

The family order does not authorize mutation, publication, a new dependency, or
execution of consumer code. A remaining prerequisite produces `dependency-first`;
a selected native parser/provider/capability design produces `contract-first`.
Other candidates are `port-now`, subject to their existing authority and
behavior contracts. No `keep-python` class remains.

Document-canon inventory is already implemented by native
`structured-analysis document-inventory`. Its generic responsibility findings
remain derived from dependency declarations and upstream coverage rules.
Preserve this owner rather than restoring a Python compatibility implementation.

## Native Surface Manifest and Producer Identity

`agent-canon surface-manifest` owns the normalized snapshot, document check, and
forbidden-root listing, with `agent-canon.surface-manifest.v2`. Default producer identity v3 binds actual binary, source root and manifest; only the current executable can run outside source root. Explicit Python producer v2 still verifies paired contained paths, hashes, foreign-reader and staleness, not a native fallback. See [runtime surface contract](../runtime/SHARED_RUNTIME_SURFACES.md). Source graph and surface manifest share the native skill-projection registry; the frozen Python corpus remains an oracle for query/context/export.

## Native DOCX Extraction and Caller Closure

`tools/bin/agent-canon extract-docx` owns the public `extract-docx` catalog
route and selects `tools/runtime/dispatch/agent-canon/src/extract_docx.rs`.
The Python implementation is retired; the Python CLI test remains as an
independent input/oracle harness and invokes the native product command.
The `tool-docs.toml` entry and public DOCX guide name the same native owner.

The migration preserves the schema-v1 bundle, member order and hashes,
paragraph/table/Office Math Markdown, CLI status split, source snapshot checks,
absent-or-empty output reservation, and stage/readback/publish/rollback flow.
Archive names come from raw ZIP name bytes and flags: bit 11 selects UTF-8,
otherwise CP437 is decoded, and names are truncated at NUL as CPython
`ZipInfo` does. Unicode 15 NFC and full case folding retain portable member
identity; Stored, Deflate, BZIP2, and LZMA methods remain available. The safe
Expat 2.9 port matches the frozen 20-case ElementTree acceptance and event
corpus, including encoding, namespaces, default attributes, entities, and depth;
this is not a universal XML-equivalence claim. External entity references fail
without external I/O. The DOCX owner opens the
caller-selected input and canonical output parent as capabilities and does not
apply the separate external-runtime artifact boundary to the user's bundle.
Heading suffixes reuse the shared Unicode 15 decimal parser while preserving
Python's `isdigit` selection and `int(character)` failure for nondecimal Digit
characters. Multiple paragraph-property blocks retain the original search order.
XML elements live in a flat indexed arena; parsing, lookup, text extraction,
table traversal, and destruction do not recurse or add a nesting limit.

The previous Python helper-mock readback test is replaced by a native
transaction-boundary check over real staged bytes; it asserts no publication,
stage cleanup, and preservation of an admitted empty output. The preserved CLI
tests keep the late-failure and output transaction oracles. The XML corpus
continues to freeze the old ElementTree events and Markdown projection. This
closes the known DOCX caller set.

## Remaining migration work

Use the live tool catalog and Git references to identify owned implementations
and their callers when a remaining port is requested. Validate the affected
CLI and runtime using the existing release and environment checks; a dedicated
migration inventory or source-layout audit is not part of runtime admission.

## Port Acceptance and Validation

A port is ready only after the native implementation preserves the selected
CLI/API, schemas, output and exit semantics, side effects, root capabilities,
and consumer/provider contracts. Retire the old own-Python implementation and
update the complete known caller closure. A native wrapper, catalog row,
successful compile, or smaller Python-file count is insufficient evidence.

Preserve existing behavior oracles. Compare old/new behavior on the same
fixtures, including failure and authority-boundary cases, before retiring the
old implementation. Add focused cases for changed guarantees without weakening
assertions. Use the shared runtime for selected Rust formatting, clippy,
tests/build, catalog and caller checks, and the existing five-host release
matrix where native distribution guarantees change. The integration owner
selects and records those runs; source-only planning is not validation.
