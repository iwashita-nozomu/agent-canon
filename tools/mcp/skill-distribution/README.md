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

This optional Rust service serves a bounded read-only view of canonical Skills
from a pinned Git commit. It was started from `main` at
`bc26c4f0157b0260ad92ee1c275546819424984c` for Issue #1602. The source catalog
and the bounded reader remain the owners of Skill identity and byte ranges.

The server requires an external JSON allowlist. Catalog membership by itself
does not grant distribution permission. Each allowlisted Skill lists every
repository resource needed by its relative Markdown links; startup fails if a
link resolves outside that closure. No default allowlist is supplied.

## MCP interface

The server uses the official Rust MCP SDK `rmcp` 3.15.0 and Streamable HTTP at
`/mcp`. Standard `resources/list` and `resources/read` expose exact source bytes
under source-and-allowlist-snapshot-qualified `agentcanon://` URIs. `resources/read` refuses bodies
larger than 65,536 bytes; callers can continue through these read-only tools:

| Tool | Result |
| --- | --- |
| `agentcanon_list_skills` | Allowlisted IDs, summaries, blob hashes, and resource IDs |
| `agentcanon_search_skills` | Case-insensitive ID and summary search |
| `agentcanon_get_skill` | UTF-8 body chunks with revision, byte offsets, hash, and EOF flags |
| `agentcanon_list_resources` | The allowlisted resources and their source hashes |
| `agentcanon_get_resource` | UTF-8 chunks addressed by opaque resource ID |
| `agentcanon_status` | Active revision, stale state, and read availability |

Every tool response carries the Git `sourceRevision` and a `snapshotRevision`
that also binds the exact allowlist. Clients pass `snapshotRevision` on each
later page. The server retains the previous snapshot after one successful
source update; a cursor older than that returns an explicit `revision_expired`
error. A changed allowlist invalidates previous snapshot cursors immediately.
Chunk sizes are limited to 65,536 bytes. Results include both `structuredContent`
and a text block for clients that only consume text.

The service has no write, shell, arbitrary path, or URL-fetch operation. Source
paths are read from Git objects only after allowlist and reference-closure
validation. Each selected blob must be a regular Git file and valid UTF-8.
Individual resources are capped at 16 MiB and an active snapshot at 64 MiB.

## Allowlist

Pass a JSON file outside the source tree. This example is a shape only; it does
not authorize these resources for deployment:

```json
{
  "version": 1,
  "skills": [
    {
      "id": "example-skill",
      "resources": ["documents/approved-reference.md"]
    }
  ]
}
```

The ID must exist in `agents/skills/catalog.yaml`. Paths are repository-relative
regular files. Hidden roots and private result roots are rejected. Relative
links in Skills and their approved Markdown resources must resolve to another
explicit resource or an independently allowlisted Skill.

## Run locally

Build and run from the repository root:

```sh
cargo run --manifest-path tools/mcp/skill-distribution/Cargo.toml
```

Set these variables first:

| Variable | Required | Default |
| --- | --- | --- |
| `AGENT_CANON_SKILL_MCP_SOURCE_ROOT` | Yes | — |
| `AGENT_CANON_SKILL_MCP_ALLOWLIST` | Yes | — |
| `AGENT_CANON_SKILL_MCP_SOURCE_REF` | No | `refs/remotes/origin/main` |
| `AGENT_CANON_SKILL_MCP_BIND` | No | `127.0.0.1:8787` |
| `AGENT_CANON_SKILL_MCP_POLL_SECONDS` | No | `300` |
| `AGENT_CANON_SKILL_MCP_MAX_STALE_SECONDS` | No | `3600` |
| `AGENT_CANON_SKILL_MCP_ALLOWED_HOSTS` | Public bind | — |
| `AGENT_CANON_SKILL_MCP_ALLOWED_ORIGINS` | Public bind | — |

The service reads an already-present full branch ref. It does not fetch the
remote repository or create credentials. A deployment owner must update that
ref through a separately authorized source updater. Each poll rereads the
allowlist, resolves the ref to a commit, and builds a complete in-memory
snapshot before switching. A changed allowlist invalidates previous-revision
cursors, so removed resources stop being served after the next successful
poll. Failed updates retain the last-known-good snapshot as stale for at most
`AGENT_CANON_SKILL_MCP_MAX_STALE_SECONDS`; reads then fail with
`stale_snapshot_expired` until a valid snapshot is loaded.

Without OAuth configuration the process only permits a loopback bind. For a
public bind, configure all of these environment variables:

- `AGENT_CANON_MCP_OAUTH_ISSUER`
- `AGENT_CANON_MCP_OAUTH_RESOURCE`
- `AGENT_CANON_MCP_OAUTH_METADATA_URL`
- `AGENT_CANON_MCP_OAUTH_INTROSPECTION_URL`
- `AGENT_CANON_MCP_OAUTH_CLIENT_ID`
- `AGENT_CANON_MCP_OAUTH_CLIENT_SECRET`
- optionally `AGENT_CANON_MCP_OAUTH_SCOPE` (defaults to `mcp:read`)

The resource middleware uses RFC 7662 token introspection. It requires an active
token whose audience matches the configured MCP resource and whose scopes
include the configured read scope. Secret values are read from the environment
and are not logged. The OAuth issuer must implement MCP's OAuth 2.1 discovery,
resource-indicator, and client registration requirements.

## Current provider boundary

This commit contains a native Rust Streamable HTTP service and a generic OAuth
introspection resource guard. It does not contain a Cloudflare Workers adapter,
the authorization-server implementation, OAuth client registration or redirect
configuration, a GitHub source updater, or any deployment configuration. The
official Cloudflare guide uses its Workers OAuth Provider package; that
provider integration remains unimplemented under the Rust/shell-only tool
constraint. Cloudflare's Rust Worker guide requires the `wasm32-unknown-unknown`
target, which is not installed in the validation environment. Completing the
Cloudflare adapter therefore requires a choice: authorize a JavaScript Worker
wrapper using Cloudflare's official OAuth Provider package, or select an
existing OAuth 2.1 issuer and build/test a Rust Worker resource adapter against
its discovery and introspection endpoints. No client was connected beyond the
local MCP protocol readback.

The official MCP protocol and transport contracts are documented at
[MCP transports](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports),
[MCP resources](https://modelcontextprotocol.io/specification/2025-06-18/server/resources),
[MCP authorization](https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization),
and the [official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk).
Cloudflare's [Rust Worker support](https://developers.cloudflare.com/workers/languages/rust/)
and [MCP OAuth guide](https://developers.cloudflare.com/agents/model-context-protocol/protocol/authorization/)
are the provider references for a later adapter.
