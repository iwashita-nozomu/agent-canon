<!--
@dependency-start
contract agent-runtime
responsibility Defines the private feedback/knowledge command boundary and its external agent-canon-log storage route.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/private_feedback.rs owns native private storage and sync semantics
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
