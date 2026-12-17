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

Use the top-level [`bootstrap.sh`](../bootstrap.sh) for the shared AgentCanon
runtime. It requires an authorized control root. The default runtime is the
bootstrap-owned ignored `.runtime/` under the explicit control root:

```bash
/absolute/path/to/agent-canon/bootstrap.sh \
  --repository-root /absolute/path/to/agent-canon \
  --control-parent-root <authorized-control-root> <operation>
```

| Plane | Owner | Examples | Side-effect rule |
| --- | --- | --- | --- |
| `tool-container` | shared AgentCanon runtime | Rust CLI, Python tools, LSP, catalog-native CLI | one non-root container; source read-only; external artifacts |
| `host-adapter` | bootstrap/host | Docker, Git/archive, Codex launch | typed allowlist; credentials stay host-side |
| `project-container` | parent project | product build, test runner, GPU | project-owned Docker/test contract |
| `source` | AgentCanon checkout | policy/docs/design edits | explicit mutation only; no runtime output |

For a project-owned GPU workload, follow
[gpu-execution](../agents/skills/gpu-execution.md): run the prescribed command
with its configured GPU/image first; diagnose the relevant route only after
failure. Native Docker below applies when it is already the project's route.
No AgentCanon runner or admission environment is required for ordinary runs.

```text
docker run --rm --gpus device=<selected-GPU> <image> <argv...>
```

This is a project execution route, not a requirement of the AgentCanon tool
container. The [admission adapter](../documents/experiments/gpu-direct-command.md)
is optional and applies only when reservation is explicitly required.

The AgentCanon runtime uses one shared image and at most one resident container
per authorized control root. It does not create project/task-specific images,
containers, virtualenvs, Cargo toolchains, or volumes. Docker daemon rootful vs
rootless mode is irrelevant to the route; the container process is always
non-root. The container has no Docker socket, host HOME, global Codex state,
GitHub token, SSH agent, or general network.

## Public commands

Rust first-class commands retain their existing public shape:

```bash
agent-canon docs check ...
agent-canon semantic-index ...
agent-canon structured-analysis ...
agent-canon oat-step-diagnosis --input <explicit-cohort.json> --oat-root <pinned-OAT-checkout> --proxy-model <local-snapshots/revision>
agent-canon scip-index index ...
agent-canon scip-index query ...
agent-canon git-dependency-diff-summary ...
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

`oat-step-diagnosis` is an explicit offline command. It uses only a caller-
selected JSON cohort, a clean OAT checkout at the pinned revision, and a local
Hugging Face snapshot; it does not discover sessions, download models, or run
during ordinary log analysis. See the [OAT step diagnosis guide](../documents/tools/oat_step_diagnosis.md)
for its cohort schema, split rules, artifact, and limits.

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
| tool/workflow drift | `tools/bin/agent-canon tool-drift --root .` |
| responsibility scope | `tools/bin/agent-canon responsibility-scope --root .` |
| scoped StableHLO SSA closure | `tools/bin/agent-canon stablehlo-value-closure` |
| theorem graph proof-frontier checks | `tools/bin/agent-canon theorem-graph-circularity-check` |
| generated artifact guard | `tools/bin/agent-canon generated-artifact-guard` |
| archive state | `tools/bin/agent-canon runtime-log-archive-git status` |
| Codex runtime summary export | `tools/bin/agent-canon export-codex-runtime-summary` |
| eval archive structure | `tools/bin/agent-canon eval-accumulation-check` |
| path-risk/profile selection | `tools/bin/agent-canon classify-path-risk` |
| one-shot LSP code analysis | `tools/bin/agent-canon lsp-code-analysis analyze --root <root> --format json` |
| Markdown/links/Mermaid | `tools/bin/agent-canon docs check` |
| semantic repository search | `tools/bin/agent-canon semantic-index ...` |
| notebook quality | `tools/bin/agent-canon notebook-quality [--changed|--all] [paths...]` |
| bounded Skill read and EOF admission | `bootstrap.sh ... tool run --root <registered-project> skill-document-reader -- ...` (shared tool container) |

## Artifact and archive route

Tool output, cache, Cargo target, SQLite, reports, hook events, dashboards,
evals, and temporary files go to task-specific directories below the external
runtime root. Do not rely on source-local `reports/`, `.agent-canon/`,
`target/`, `$HOME/.cache`, or `$HOME/.local` defaults.

Existing eval producers remain the producer owner. `eval collect` creates a
versioned collection in the runtime spool; `eval sync` invokes the native
runtime-log archive command to publish to the separate
[`agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository. Archive branch/retention belong to that repository. Publication is
successful only after remote ref/tree/blob readback; failure retains spool and
receipt for retry. See [Runtime Log Archive](../documents/runtime/runtime-log-archive.md).

`tools/bin/agent-canon generate-agent-improvement-guide` reads the mounted
runtime hook archive and repository-qualified GitHub Issue URLs from run-local
private packets as read-only evidence. Its generated guide is another external
runtime artifact and is not permission to change source, Issue, or archive
state.

## Host adapters and credentials

Bootstrap host operations are typed and allowlisted: Docker image/container
lifecycle, target Git identity, archive clone/fetch/commit/push/readback, and
the explicitly scoped embedding request. Issue/PR publication is owned by the
GitHub workflow and is not an arbitrary bootstrap shell operation. Unknown
options, shell fragments, arbitrary remotes, and arbitrary URLs are rejected.

Credential mode may be `none`, `ssh-agent`, `git-credential-helper`, or a
named provider secret. Receipts keep mode, provider/remote digest, byte counts,
and exit status only; they never contain secret values, paths, headers, or raw
payloads. Network stays on the host adapter; the resident tool container is
`network=none`.

## Update route

For a shared change, read
[AgentCanon Update Skill](../agents/skills/agent-canon-update.md), edit the
AgentCanon source or a qualified ignored development clone, run focused tests,
open the AgentCanon PR, and read back merged `main`. Parent repositories are
updated only after the merge. Do not restore a vendor/submodule or root
projection route.

Issue ownership is explicit: [#841](https://github.com/iwashita-nozomu/agent-canon/issues/841)
owns local bootstrap, shared runtime, side-effect isolation, skills, eval, and
archive lifecycle. [#821](https://github.com/iwashita-nozomu/agent-canon/issues/821)
owns prebuilt artifact build/distribution.

## Validation

For tool/runtime documentation or code changes:

```bash
git diff --check
python3 -m pytest -q tests/agent_tools/test_tool_dispatch.py
```

For bootstrap/container changes, add:

```bash
python3 -m pytest -q tests/bootstrap \
  tests/tools/test_bootstrap_container_contract.py
```

Select broader checks from
[Runtime Profiles And Check Matrix](../documents/runtime/runtime-profiles-and-check-matrix.md).
Each failure report must identify whether the failing code is AgentCanon tool
runtime, host adapter/archive, or project execution code.
