# AgentCanon tools

<!--
@dependency-start
contract tool
responsibility Documents the standalone AgentCanon tool surface and execution-plane boundary.
upstream design ../documents/runtime/bootstrap-runtime.md shared bootstrap user contract
upstream design ../documents/runtime/runtime-log-archive.md external archive publication contract
upstream implementation ../bootstrap/host/lifecycle/entrypoint.sh host distribution
upstream implementation runtime/dispatch/agent-canon/src/runtime_boundary.rs external artifact boundary
upstream design catalog.yaml public tool registry
downstream implementation runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates catalog documentation
@dependency-end
-->

AgentCanon owns the Rust CLI, shell entry points and [tool catalog](catalog.yaml).
Projects own their automation, tests and execution environments.

## Execution planes

[Bootstrap](../bootstrap.sh) maintains host installation and the
[evidence archive](../documents/runtime/runtime-log-archive.md). Run the installed
CLI directly. In a source checkout, `tools/bin/agent-canon` resolves
`AGENT_CANON_NATIVE_BIN`, the crate-local build or the installed CLI.

Use the project runner for [dependencies, Dev Containers and GPU workloads](../agents/skills/environment-maintenance.md).
Keep credentials and user data with their existing owners.

## Public commands

Use native providers directly for standard operations:

```bash
markdownlint-cli2 <edited-paths>
```

Run native and external tools in the environment that owns them. Use `agent-canon <command>` for AgentCanon's own native commands.

### Native CLI release workflow

The CLI, Python provider and skill MCP share the [Cargo workspace](Cargo.toml) and lockfile.

The workflow invokes the release owner from the checked-out source:

```sh
cargo run --locked \
  --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml \
  -- native-release <operation>
```

`native-release prepare` assigns the version and validates the mainline source,
`select-artifacts` selects retained CI attempts, and `publish` verifies, resumes,
and reads back a GitHub draft release. Build jobs invoke package creation and
verification from the same checkout's native executable. Windows rebuild
compares the verified packages and executable with standard `cmp` and `diff`.

## Source maintenance guides

Choose the guide for the implementation being maintained; this is not a startup
reading list or a second command catalog.

| Responsibility | Guide |
| --- | --- |
| Internal orchestration, skill helpers, and template rendering | [Internal tool areas](agent/README.md) |
| Language-specific and cross-language static analysis | [Static analysis tools](validation/code/static/README.md) |

## Catalog and ownership

`tools/catalog.yaml` is the machine-readable catalog. The
`agent-canon tool-catalog` command lists entries marked `public: true`.
Bootstrap, CI, and skills can invoke internal entries by their registered ID.
The catalog owns command identity,
audience, placement, and typed dispatch metadata. Use the existing
catalog/checker owners rather than adding a second README registry.

| Need | Owner command |
| --- | --- |
| catalog shape and docs wiring | `tools/bin/agent-canon tool-catalog` |
| responsibility scope | `tools/bin/agent-canon responsibility-scope --root .` |
| archive state | `tools/bin/agent-canon runtime-log-archive-git status` |
| Codex runtime summary export | `tools/bin/agent-canon export-codex-runtime-summary` |
| eval archive structure | `tools/bin/agent-canon eval-accumulation-check` |
| Markdown/links/Mermaid | [native Markdown checks](../documents/design/formatting.md#markdown-execution) |

## Artifact and archive route

Tool output, cache, Cargo target, SQLite, reports, hook events, dashboards,
evals, and temporary files go to task-specific directories below the external
runtime root. Do not rely on source-local `reports/`, `.agent-canon/`,
`target/`, `$HOME/.cache`, or `$HOME/.local` defaults.

Existing native evaluators own the results. Standard main CI uploads a
versioned collection; the native runtime-log archive command is used to publish to the separate
[`agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository. Archive branch/retention belong to that repository. Publication is
successful only after remote ref/tree/blob readback; failure retains spool and
receipt for retry. See [Runtime Log Archive](../documents/runtime/runtime-log-archive.md).

## Host adapters and credentials

Use configured host credentials for authorized Git and archive operations.
Keep secrets out of commands, logs and receipts. [GitHub publication](../agents/skills/pr-processing.md)
uses the connected session and the selected repository.

## Update route

The [AgentCanon update workflow](../agents/skills/agent-canon-update.md) covers
source changes, publication and adoption. Project automation stays with its owner.

## Validation

Check the affected entry points and `git diff --check`. Host distribution
checks live in `tests/bootstrap`. See the [validation guide](../documents/runtime/runtime-profiles-and-check-matrix.md)
for additional checks required by the affected behavior.
