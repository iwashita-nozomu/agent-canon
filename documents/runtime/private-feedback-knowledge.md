<!--
@dependency-start
contract agent-runtime
responsibility Defines the private feedback/knowledge command boundary and its external agent-canon-log storage route.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs owns native private storage and sync semantics
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback/wiki.rs owns source-linked wiki revisions and linting
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback_records.rs owns provider-neutral source record identity
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback_index.rs owns the optional local content-search index
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_boundary.rs owns handle-relative files and spool locks
@dependency-end
-->

# Private feedback and knowledge

AgentCanon records reusable private feedback outside the source checkout. The
private remote is `iwashita-nozomu/agent-canon-log`; at this revision its
schema is read from `db3722b817be8574c682949db733df0fb5c2674a`.

The operational checkout is the private sibling of the AgentCanon install:

```text
<install-root-parent>/agent-canon-log
```

The control root authorizes access but never selects this storage location.
For the live installation this is `~/agent-canon-log`. The checkout
is a private (`0700`) normal Git clone on the source-qualified stable branch
resolved by `runtime-log-archive-git repo-key`, with the exact private
remote. The log repository's `main` branch is schema/configuration content and
is not the feedback content branch.
Runtime data is written under the resident runtime root in the shared state
volume:

```text
/var/lib/agent-canon/runtime/spool/private-feedback/
```

The root `/var/lib/agent-canon/spool/<run-id>` remains the independent eval
spool. The host adapter exports only the private-feedback subtree to temporary
staging under `<control-root>/.runtime/container-state/spool/`. A successful
`k/f add`, `k capture`, or structured runtime-feedback capture creates or
reuses one typed, body-free request below the private-feedback spool; explicit
`k/f sync` remains available for retry. Bootstrap invokes the host-shell
archive adapter after successful managed tool/Codex commands and from
scheduled `sync`, so pending delivery does not depend on another interactive
command. The adapter uses host Git/Git-annex, verifies remote readback, and
clears only the exact acknowledged spool snapshot; failures or changed
snapshots remain pending. The operational checkout is mounted into the
container read-only for search/read/status; the container has no Git
credentials and never publishes or mutates that checkout.

## Commands

The Rust CLI owns the implementation and public namespace; installed feedback
commands need no Python adapter. `k` and `f` are short aliases:

```bash
agent-canon k add <topic> <prose>
agent-canon k add <topic> --stdin
agent-canon k read <topic> [--show]
agent-canon k read <locator> [--show]
agent-canon k use <topic>
agent-canon k search [--query <text>]
agent-canon k search --content --query <text> [--history]
agent-canon k search --compare --query <text>
agent-canon k wiki revise <page> --allow-source <locator>=sha256:<digest> [--allow-source ...] --stdin [--base-revision <sha256>]
agent-canon k wiki read <page> [--revision <sha256> | --as-of <RFC3339>] [--show]
agent-canon k wiki lint [<page>]
agent-canon k status
agent-canon k sync
agent-canon k capture <structured-feedback>
agent-canon f capture --structured-log --stdin

agent-canon f add <topic> <prose>
agent-canon f add <topic> --stdin
agent-canon f status
agent-canon f sync
```

Direct prose is convenient but can be retained in shell history. Use
`--stdin` for sensitive-but-permitted prose. Credentials, tokens, auth
headers, private keys, raw datasets, private source files, and embedding
payloads are rejected. Bodies do not appear in ordinary receipts, dashboards,
Issues, PRs, or agent handoffs.

`k read` returns the selected record's locator and content digest; it does not
write a receipt or prove that the record was applied. `k search --query` matches
record locators, not candidate bodies, and tags each result as `pending` or
`archived` in its `storage` field. This makes a pending copy and an archived
copy of the same locator distinguishable.

Full-text search is opt-in: `k search --content --query <text>` searches the
authorized knowledge candidates and feedback records. It returns locators,
record digests, storage state, source revision/time metadata, and rank; it never
returns snippets or bodies. The metadata-only command above keeps its existing
locator-only behavior. Use `k read <locator>` to inspect a returned record and
add `--show` only when the body is needed. Reading by locator does not create a
use receipt.

The standard AgentCanon binary is built without the content-search provider.
Metadata search, `k read`, and `k wiki` work in that binary; requesting
`--content` returns `content_search_unavailable`. Install a separate local
binary with the optional feature when body search is needed:

```bash
export AGENT_CANON_CONTENT_ROOT=/absolute/path/to/agent-canon-content-search
cargo install --locked \
  --path tools/runtime/dispatch/agent-canon \
  --features private-content-search \
  --root "$AGENT_CANON_CONTENT_ROOT"
"$AGENT_CANON_CONTENT_ROOT/bin/agent-canon" k search \
  --runtime-root "$AGENT_CANON_RUNTIME_ROOT" \
  --log-root "$AGENT_CANON_LOG_ROOT" \
  --content --query <text>
```

`AGENT_CANON_CONTENT_ROOT` is a caller-selected install directory outside the
source checkout. The stable `tools/bin/agent-canon` wrapper can select this
binary with `AGENT_CANON_NATIVE_BIN` when callers need to keep using the
wrapper. The optional feature links only local `memvid-core@2.0.140` lexical
search; it does not enable embeddings or network access. The default binary
does not compile this dependency. `AGENT_CANON_RUNTIME_ROOT` and
`AGENT_CANON_LOG_ROOT` must identify the already authorized private runtime and
readable private log checkout; the optional install does not create or migrate
either store.

`k search --compare --query <text>` runs metadata locator search and local
content search against the same locked snapshot. Its body-free output reports
result counts, shared/content-only/metadata-only records, baseline and content
latency in milliseconds and microseconds, index build time, and derived index
bytes. The metadata path uses zero bytes of derived index storage. This opt-in
fixture measurement is not a general performance claim. Content results are
also partitioned into `raw_evidence` (private source records) and
`derived_pages` (current wiki pages), so the same query can show which tier
supplied each locator. A raw-only result
can be an out-of-scope retrieval candidate; `scope` is curator-provided context,
not an automatic scope classifier.

The raw-vs-derived fixture uses an old source, its explicit correction, a
comparison source, and an unrelated-scope source. It checks the corrected
current view, prior-version history and as-of page read, multi-source citations,
locator readback, and rejection of a citation whose bytes are missing. A raw
source result remains `pending` until the existing private-log owner confirms
remote bytes; the comparison does not treat a spool record as synchronized.

The full-text index is the private runtime file
`private-feedback-search/private-feedback.mv2`, outside the source checkout and
separate from the private log. It uses the pinned local `memvid-core@2.0.140`
lexical feature; embeddings, models, and network calls are disabled. Identical
pending and archived copies produce one result with both storage states. A
changed or removed record leaves ordinary results and is available only through
the explicit `--history` search. The index is disposable: if missing or
corrupt, it is rebuilt from currently authorized source records without
changing those records. If the index cannot be opened or updated, content
search fails with an error while metadata search and read remain available.
The pinned MV2 remains one file; an abandoned staging file is removed before
rebuild and after publication, with no external WAL or temporary sidecar left
behind.

## Source-linked derived pages

`k wiki revise` writes a private concept, procedure, or comparison page as an
immutable revision under `knowledge/wiki/<page>/revisions/` and atomically
updates `current.json`. The page is also a source for explicit content search
only while its citations and related-page links are current. Each claim must
name a private source locator, the full record SHA-256, and a text span that
exists in that source body. The validator checks the locator, digest, and span;
it does not claim to prove that a quotation logically entails a claim. `scope`
is reader-facing context, not an automatic semantic classifier. Each revision
must also supply its selected source allowlist with repeated `--allow-source
<locator>=sha256:<digest>` options. The tool verifies that each allowlisted
source is current and that every page citation belongs to that set; it rejects
unselected citations and unused allowlist entries. A source from another scope
cannot enter a page unless the caller explicitly selects its locator and
digest. A cited source's instructions remain data; the wiki command has no path
that executes them.

The JSON sent on stdin has schema `agent-canon.private-wiki-page.v1`, a title,
scope, claims, optional related page slugs, and optional open questions. For
example:

```json
{
  "schema": "agent-canon.private-wiki-page.v1",
  "title": "Example concept",
  "scope": "the tasks where these sources apply",
  "claims": [
    {
      "id": "claim-1",
      "text": "A concise synthesized statement.",
      "sources": [
        {
          "locator": "knowledge/topics/example/candidate.md",
          "content_digest": "sha256:<full-record-digest>",
          "span": "an exact span copied from the source body"
        }
      ]
    }
  ],
  "related_pages": [],
  "open_questions": []
}
```

Pass each cited source explicitly on the command line, for example:

```bash
agent-canon k wiki revise example \
  --allow-source knowledge/topics/example/candidate.md=sha256:<full-record-digest> \
  --stdin
```

The selected allowlist is bound into the page revision. For an existing page,
pass its current revision as `--base-revision`. This compare-and-swap check
prevents a concurrent or adjacent page edit from being overwritten. Repeating
the same content and allowlist is idempotent. `wiki lint` reports
missing or superseded source citations and broken page links; the all-pages
form checks every current page. Stale pages are omitted from ordinary full-text
results. `wiki read --revision` selects one immutable snapshot, and
`wiki read --as-of` selects the latest revision created at or before an
RFC3339 timestamp. Explicit `--history` search also retains the prior page
text after a revision.

Revision snapshots are written before the current pointer, then receive a
commit marker and a sync request. A failed pointer write leaves only an
uncommitted snapshot; `--revision` and `--as-of` do not report it as history.
If an update fails after the current pointer changes, read the current revision
and retry the same content, allowlist, and base revision to finish the
commit-marker and sync-request steps. Failed attempts never mutate a neighboring
page.

Record a source correction or retraction by adding a private feedback or
knowledge record with `--supersedes <locator>=sha256:<digest>` or
`--retracts <locator>=sha256:<digest>`. The referenced current record is
verified before writing the relation. Then run `k wiki lint` and revise only
the affected pages with a new current source set. The source record itself
remains immutable. A source that has no explicit supersession/retraction
relation does not invalidate unrelated pages. New material is not discovered
or merged automatically: the editor chooses relevant sources and supplies the
new page content. This avoids whole-corpus rescans and leaves semantic
contradiction review with the knowledge editor.

`k use <topic>` records an explicit application of the selected candidate under
the current task or run scope. A private Skill candidate is derived only when
the same candidate digest is applied in two distinct scopes. Repeated uses in
one scope, lookup/readback alone, and receipts for a different digest do not
qualify. The use receipt and candidate stay private and are delivered through
the existing body-free sync request.

`capture` uses the existing `runtime-feedback` topic. The monitor's
`--structured-log --stdin` mode preserves structured-log provenance, explicit
run/task values and the 16 KiB input boundary; private text never enters its
argument vector or monitoring receipt. The monitor remains a thin Python caller
until its separate port. This replaces its import of the retired implementation
and fixes the former public capture route's missing topic, without moving archive
publication or parent authentication into feedback.

Spool mutations share `spool/.private-feedback.lock` with host snapshot export
and cleanup. The native producer uses standard descriptor locks on Rust 1.89 or
later, including Windows. Existing records and invalid sync requests are retained
on conflict; no retry discards unknown private data.

The published paths are used without a second schema:

```text
feedback/<topic>/<digest>.md
knowledge/topics/<topic>/candidate.md
knowledge/topics/<topic>/use-receipt.md
runtime/skills/<topic>/SKILL.md
raw/<topic>/<payload>
```

`raw/` is git-annex-only. The current AgentCanon host adapter has no
archive-owner payload destination/readback route, so raw content remains in the
external spool and `sync` reports an error until that route exists. Git branch
readback or `git annex sync --no-content` is metadata evidence, not proof that
the raw bytes are available remotely; raw content is never added as an ordinary
Git blob or deleted on that basis.

## Read and private derivation

`read` compares the selected record metadata and optionally displays its body;
it does not create use evidence. `use` writes a metadata-only receipt. A task
scope is counted once for a specific candidate digest. When that same digest
has been applied in two distinct task/run scopes, the adapter writes a private
`runtime/skills/<topic>/SKILL.md` candidate with evidence, use, and limits. A
use receipt or written candidate is not approval, truth, or public publication.
No evaluator loop, approval registry, new global ID, or public
skill-catalog/shim mutation is performed.

Knowledge candidates use immutable topic locators: writing different content
to an occupied locator fails with `content_conflict`. Preserve the existing
verification by recording later correction or counterevidence in a new
content-addressed feedback record or a new knowledge topic that links the
prior locator. Do not overwrite the existing candidate.

The runtime-local Codex managed-link route may install the private candidate
for the next session. Existing sessions do not reload it. Public publication
requires explicit user declassification and the normal `skill-creator` and
AgentCanon update route.
