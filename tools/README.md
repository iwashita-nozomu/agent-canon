# AgentCanon tools

<!--
@dependency-start
contract tool
responsibility Documents the standalone AgentCanon tool surface and execution-plane boundary.
upstream design ../documents/runtime/bootstrap-runtime.md shared bootstrap user contract
upstream design ../documents/runtime/runtime-log-archive.md external archive publication contract
upstream implementation runtime/dispatch/agent-canon/src/bootstrap_runtime.rs lifecycle implementation
upstream implementation runtime/dispatch/agent-canon/src/tool_dispatch.rs typed dispatch implementation
upstream implementation runtime/dispatch/agent-canon/src/runtime_boundary.rs external artifact boundary
upstream design catalog.yaml public tool registry
downstream implementation runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates catalog documentation
@dependency-end
-->

`tools/` is owned by the standalone AgentCanon source repository. It contains
the Python tools, Rust/CLI wrappers, host adapters, checkers, and tool catalog
used by AgentCanon. A parent repository does not vendor this directory, copy it
into its own `tools/`, or create a symlink view. Parent automation and project
tests stay parent-owned.

`tools/bin/agent-canon` resolves its source root from `BASH_SOURCE` and executes
the selected native CLI. It accepts an explicit `AGENT_CANON_NATIVE_BIN`, an
existing crate-local build, or the installed CLI on PATH. This selection is
independent of the caller's working directory. Shared-runtime catalog commands
use `bootstrap.sh` with the explicit install, control and project roots below.

## Execution planes

Use the installed [host bootstrap](../agents/canonical/CLI_ENTRYPOINTS.md#host-entrypoint). [Runtime boundaries](../documents/runtime/bootstrap-runtime.md#hostcontainer-activation-boundary) distinguish the offline resident from host Docker/Git/credentials and from project execution. Source changes require explicit authority and do not contain runtime output.

For project GPU work select its [configured GPU route](../agents/skills/gpu-execution.md); [admission](../documents/experiments/gpu-direct-command.md) is optional when reservation is requested. Ordinary runs do not need AgentCanon's tool resident.

## Public commands

Rust first-class commands retain their existing public shape:

```bash
agent-canon docs check ...
agent-canon structured-analysis ...
```

Python tools are not made into flat global executables. A public catalog entry
is callable through the namespaced route using its typed descriptor:

```bash
/absolute/path/to/agent-canon/bootstrap.sh \
  --repository-root /absolute/path/to/agent-canon \
  --control-parent-root <authorized-control-root> \
  tool run --root <project-root> <catalog-id> -- <args...>
```

Catalog-declared native CLI commands use the same route and execute their fixed
argv prefix directly inside the authenticated tool container; they do not add
host executables or shell-command dispatch.

### Native CLI release workflow

The workflow invokes the release owner from the checked-out source:

```sh
cargo run --locked \
  --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml \
  -- native-release <operation>
```

`native-release prepare` assigns the version and validates the mainline source,
`select-artifacts` selects retained CI attempts, `compare-reproducible` checks
the independent Windows rebuild, and `publish` verifies, resumes, and reads
back a GitHub draft release. Build jobs invoke package creation and verification
from the same checkout's native executable.

Invoke the prescribed command first; the dispatcher retains its admission checks.
Only after a relevant failure, follow [bootstrap](../agents/skills/agent-canon-bootstrap.md)
for route diagnosis and authorized target/lifecycle repair. Do not prepend `status`
or `target add` to every tool invocation.

The descriptor owns argv, cwd, stream, exit/signal, runtime, and effect policy;
the dispatcher validates the registered target and authenticated runtime when
the command is invoked. It rejects unknown IDs and shell command strings, and
does not infer that every internal Python file is a public command. For a
caller-selected direct command, use the argv-only route:

```bash
./bootstrap.sh --control-parent-root <root> \
  exec --root <registered-project> -- <existing-command> <args...>
```

## Source maintenance guides

Choose the guide for the implementation being maintained; this is not a startup
reading list or a second command catalog.

| Responsibility | Guide |
| --- | --- |
| Internal orchestration, skill helpers, and template rendering | [Internal tool areas](agent/README.md) |
| Language-specific and cross-language static analysis | [Static analysis tools](validation/code/static/README.md) |

## Catalog and ownership

`tools/catalog.yaml` is the machine-readable catalog. The
`agent-canon tool inventory` command lists entries marked `public: true`.
Bootstrap, CI, and skills can invoke internal entries by their registered ID.
The catalog owns command identity,
audience, placement, and typed dispatch metadata. Use the existing
catalog/checker owners rather than adding a second README registry.

| Need | Owner command |
| --- | --- |
| catalog shape and docs wiring | `tools/bin/agent-canon tool-catalog` |
| responsibility scope | `tools/bin/agent-canon responsibility-scope --root .` |
| theorem graph proof-frontier checks | `tools/bin/agent-canon theorem-graph-circularity-check` |
| generated artifact guard | `tools/bin/agent-canon generated-artifact-guard` |
| archive state | `tools/bin/agent-canon runtime-log-archive-git status` |
| Codex runtime summary export | `tools/bin/agent-canon export-codex-runtime-summary` |
| eval archive structure | `tools/bin/agent-canon eval-accumulation-check` |
| path-risk/profile selection | `tools/bin/agent-canon classify-path-risk` |
| Markdown/links/Mermaid | `tools/bin/agent-canon docs check` |
| notebook quality | `tools/bin/agent-canon notebook-quality [--changed|--all] [paths...]` |
| bounded Skill reading | `bootstrap.sh ... tool run --root <registered-project> skill-document-reader -- ...` (shared tool container) |

## Artifact and archive route

Use the [external runtime path rules](../documents/runtime/bootstrap-runtime.md#one-command-family) and [archive publication/readback](../documents/runtime/runtime-log-archive.md#publication-sequence). Tool/cache/report output has no implicit source or home fallback.

## Host adapters and credentials

The [host adapter registry](../documents/design/agent-canon-bootstrap-tool-runtime.md#shellcontainer-adapter-registry) owns typed Docker, target Git identity, archive Git and the explicitly scoped embedding request. GitHub publication stays with its workflow. Reject unknown options, shell fragments and arbitrary remotes/URLs.

Supported credential modes: `none`, `ssh-agent`, `git-credential-helper`, or named provider secret. See [receipt privacy](../documents/runtime/runtime-log-archive.md#collection-fields-and-source-boundary); network and credentials remain host-side.

## Update route

Use [AgentCanon update](../agents/skills/agent-canon-update.md) for source PR, main readback and subsequent parent adoption; no vendor/submodule or root projection. [Issue ownership](../documents/runtime/bootstrap-runtime.md#related-owners) separates lifecycle from CLI distribution.

## Validation

Select the [runtime profile checks](../documents/runtime/runtime-profiles-and-check-matrix.md#check-matrix). For changed runtime mechanisms, relevant owners are dispatcher fixtures (`tests/agent_tools/test_tool_dispatch.py`) and bootstrap/container contracts (`tests/bootstrap`, `tests/tools/test_bootstrap_container_contract.py`). Distinguish tool runtime, host/archive and project execution in failure reports.
