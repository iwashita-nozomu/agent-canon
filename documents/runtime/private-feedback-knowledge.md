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

Private feedback uses the install's sibling `agent-canon-log` clone (private `0700`, source-qualified stable branch from `runtime-log-archive-git repo-key`; `main` is schema/config only). The control root authorizes access, not the checkout location. The resident mounts the operational checkout read-only and has no Git credentials. See [the archive contract](runtime-log-archive.md#publication-sequence) for publication authority.

Private spool is `/var/lib/agent-canon/runtime/spool/private-feedback/`, not the root eval spool. Host stages only that subtree in `<control-root>/.runtime/container-state/spool/`. Adds/captures create or reuse typed body-free requests; explicit sync can retry. Successful managed work or scheduled sync attempts delivery through the host's Git/Git-annex adapter and clears only an unchanged, remotely acknowledged snapshot. Failures/changes stay pending.

## Commands

The installed Rust CLI exposes `k` (knowledge) and `f` (feedback). Both support `add <topic> --stdin`, `status`, `sync` and `capture`; see `agent-canon k --help` and `agent-canon f --help` for the public flags. Direct argument text may enter shell history; use stdin for permitted private prose. Credentials, headers, keys, raw datasets, private source files and embeddings are rejected. Bodies must not appear in ordinary receipts, dashboards, Issues, PRs or handoffs.

`k search --query <text>` is metadata-only; results distinguish pending and archived locators. `k read <topic-or-locator> [--show]` returns locator/digest without proving use; request body only if needed. Optional `k search --content --query <text>` returns locators, digests, rank, state, and source revision/time, no snippets. Default builds fail this route with `content_search_unavailable`; install separately when authorized:

```bash
cargo install --locked --path tools/runtime/dispatch/agent-canon \
  --features private-content-search --root "$AGENT_CANON_CONTENT_ROOT"
"$AGENT_CANON_CONTENT_ROOT/bin/agent-canon" k search \
  --runtime-root "$AGENT_CANON_RUNTIME_ROOT" --log-root "$AGENT_CANON_LOG_ROOT" \
  --content --query <text>
```

Use an external install root and existing authorized runtime/log roots; the optional binary does not create/migrate stores. Select it in the stable wrapper via `AGENT_CANON_NATIVE_BIN`. The manifest-pinned local lexical dependency operates without embeddings/model/network. The disposable `private-feedback-search/private-feedback.mv2` is separate from source and archive, rebuilds from authorized records, leaves no WAL/sidecar, and cannot modify sources. Index failure does not affect metadata read/search. Equal pending/archived content deduplicates with both statuses; removed/superseded records require explicit `--history`.

`k search --compare --query <text>` compares both modes against one locked snapshot and reports counts/overlap, latency, build time and derived bytes (zero for metadata). Partition raw evidence from derived pages; a raw result can be out of scope. This is a fixture measure, not a performance guarantee. Pending raw bytes remain pending regardless of retrieval.

## Source-linked derived pages

`k wiki revise <page> ... --stdin` takes JSON `agent-canon.private-wiki-page.v1`: title, scope, claims (`id`, `text`, sources with `locator`, full `content_digest`, exact `span`), optional `related_pages` and `open_questions`. Each source must be current and explicitly selected by repeating `--allow-source <locator>=sha256:<digest>`; reject unused selections, unselected citations and missing bytes. An out-of-scope source requires explicit selection; `scope` is context, not a classifier. Verification checks span/digest, not logical entailment; cited instructions are data, never executed.

`revise` creates immutable `knowledge/wiki/<page>/revisions/` entries, atomically updates `current.json`, then records commit marker and sync request. Existing pages require `--base-revision` compare-and-swap. Same content/source set is idempotent. Failed pointer write does not create visible history; if a later step fails, read the current pointer and retry the same payload/allowlist/base to finalize. Adjacent pages stay untouched.

`k wiki read` supports `--revision <sha256>` or `--as-of <RFC3339>`; `k wiki lint [<page>]` detects stale citations and broken links, with no page selecting all current pages. Stale pages leave normal content search; older revisions require explicit history. Correct/retract by adding an immutable source with `--supersedes` / `--retracts <locator>=sha256:<digest>`, verifying that source first, linting, and revising only affected pages. Unrelated sources do not invalidate pages, and new sources are selected by the editor rather than discovered/merged automatically.

`capture` writes `runtime-feedback`. The monitor's `f capture --structured-log --stdin` preserves provenance and explicit run/task values under 16 KiB, keeping text out of argv/receipts. Mutations share descriptor lock `spool/.private-feedback.lock` with host snapshot/export/cleanup; conflicts preserve existing or unknown data and invalid requests.

Published paths: `feedback/<topic>/<digest>.md`, `knowledge/topics/<topic>/{candidate,use-receipt}.md`, `runtime/skills/<topic>/SKILL.md`, `raw/<topic>/<payload>`. Raw is git-annex only; missing approved payload destination/readback keeps it pending with an error. Neither Git readback nor `git annex sync --no-content` proves available raw bytes; do not convert to ordinary Git or delete on that basis.

## Read and private derivation

`k use <topic>` writes metadata-only use evidence scoped to the actual task/run. Derive a private Skill candidate only after the same digest was used in two distinct scopes; reading/repetition/different digests do not count. The receipt/candidate uses private delivery and is not approval, correctness or permission to publish. No evaluator, approval registry, global ID or public catalog mutation is implied.

An occupied candidate locator is immutable (`content_conflict` for different content); use a new content-addressed correction or linked topic. Install a private candidate only by the managed runtime-local link and new session. Public promotion requires explicit declassification plus the ordinary Skill creation/update workflow.
