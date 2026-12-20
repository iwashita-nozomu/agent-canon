<!--
@dependency-start
contract tool
responsibility Serves an explicitly allowlisted, commit-pinned read-only view of canonical AgentCanon Skills over MCP.
upstream design ../../../documents/design/rust-agent-tool-migration.md Rust implementation ownership
upstream implementation ../../runtime/dispatch/agent-canon/src/catalog/skill_routes.rs canonical Skill ID, purpose, and path records
upstream implementation ../../runtime/dispatch/agent-canon/src/skill_document_reader.rs immutable UTF-8 byte ranges and EOF
downstream design ../../../documents/operations/BRANCH_SCOPE.md branch operating contract
@dependency-end
-->

# AgentCanon Skill MCP

Optional pinned, read-only Skill distribution. An external explicit allowlist is required; catalog membership alone does not authorize distribution. Relative Markdown links must close within approved resources and Skills.

## MCP interface

Streamable HTTP at `/mcp` via the [Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk). Standard resources expose exact blobs under `agentcanon://` snapshot URIs; `resources/read` and chunks cap at 65,536 bytes.

| Tool | Result |
| --- | --- |
| `agentcanon_list_skills` / `agentcanon_search_skills` | Approved identity, summary, blob and resource IDs; search is case-insensitive |
| `agentcanon_get_skill` / `agentcanon_get_resource` | UTF-8 byte ranges, exact revision/hash and EOF |
| `agentcanon_list_resources` | Approved resources and hashes |
| `agentcanon_status` | Active revision, stale state and read availability |

Tools return `sourceRevision`, allowlist-qualified `snapshotRevision`, structured content and text. Pass snapshot revision on later pages. Keep one prior snapshot on normal update; older cursors fail with `revision_expired`, and an allowlist change invalidates prior cursors immediately. Read only regular UTF-8 Git objects capped at 16 MiB/resource and 64 MiB/snapshot. No write, shell, arbitrary path or URL fetch.

## Allowlist

Supply an external version-1 JSON file using `{"version":1,"skills":[{"id":"example-skill","resources":["documents/approved-reference.md"]}]}` as the shape, not a permission grant. IDs must be cataloged; paths must be repository-relative regular files, not hidden/private result roots. Every relative link in an approved page must resolve inside approved files/Skills.

## Run locally

From the repo root, `cargo run --manifest-path tools/mcp/skill-distribution/Cargo.toml`. Under `AGENT_CANON_SKILL_MCP_` set `SOURCE_ROOT` and `ALLOWLIST`; defaults: `SOURCE_REF=refs/remotes/origin/main`, `BIND=127.0.0.1:8787`, `POLL_SECONDS=300`, `MAX_STALE_SECONDS=3600`. Public bind also requires `ALLOWED_HOSTS` and `ALLOWED_ORIGINS`.

The owner updates the pre-existing full local ref separately; the server neither fetches nor creates credentials. Each poll rereads the allowlist and validates a complete candidate before switching. Failed updates hold the prior good snapshot only within the stale budget; return `stale_snapshot_expired` afterward. Removed resources cease serving on successful allowlist adoption.

Without OAuth, loopback only. Public bind requires `AGENT_CANON_MCP_OAUTH_` fields `ISSUER`, `RESOURCE`, `METADATA_URL`, `INTROSPECTION_URL`, `CLIENT_ID`, `CLIENT_SECRET`, with optional `SCOPE` (default `mcp:read`). RFC 7662 introspection requires active token, matching audience and read scope. Never log secret values. The issuer owns [MCP discovery, resource indication and registration](https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization).

## Current provider boundary

Native [transport](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports), [resources](https://modelcontextprotocol.io/specification/2025-06-18/server/resources) and OAuth resource guard only. No deployed Workers adapter, issuer/client setup, redirect setup, GitHub updater or deployment configuration. [Official Workers guidance](https://developers.cloudflare.com/agents/model-context-protocol/protocol/authorization/) offers a JS wrapper, or separately validate a [Rust Worker](https://developers.cloudflare.com/workers/languages/rust/) against a chosen issuer and its target toolchain. Local MCP readback is not client/deployment verification.
