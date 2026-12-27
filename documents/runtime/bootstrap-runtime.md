<!--
@dependency-start
contract agent-runtime
responsibility Owns host distribution and explicit external evidence boundary.
upstream implementation ../../bootstrap.sh host entrypoint
upstream implementation ../../bootstrap/host/lifecycle/entrypoint.sh distribution and synchronization
downstream design runtime-log-archive.md archive publication
@dependency-end
-->

# Standalone Bootstrap And Shared Tool Runtime

AgentCanon distributes instructions, skills, roles and native tools on the host.
It does not launch project jobs, register projects, start a resident, allocate
GPU resources, or own project containers.

## Host/container activation boundary

Each project owns Make/Compose, dependencies and execution. Codex owns its
sessions. Invoke native analysis tools directly in their owner environment.

## One command family

```bash
./bootstrap.sh --control-parent-root <authorized-root> install
./bootstrap.sh --control-parent-root <authorized-root> update
./bootstrap.sh --control-parent-root <authorized-root> status
./bootstrap.sh --control-parent-root <authorized-root> uninstall
```

`sync` updates the managed checkout from `origin/main`, installs the latest
native release and delivers pending logs. The Linux/WSL user timer runs this
same command. For a chosen source checkout, use `--repository-root PATH`.
[Eval collection and publication](runtime-log-archive.md) use their native owners.

## Install source transition

Update and sync advance the installed source using `origin/main`. They update
the managed native release and links without modifying project checkouts.
Source synchronization failure does not discard pending archive records.

## What is installed and where

Personal `install` and `update` use the [native release](../../README.md#native-cli-distribution)
and the commands already on PATH. Missing tools go in `~/.local/bin`.
The [host adapter](../../bootstrap/host/lifecycle/entrypoint.sh) uses
[mise](https://mise.jdx.dev/installing-mise.html) with isolated tool storage
under `~/.local/share/agent-canon/tools`. It keeps personal shell settings intact.

| Owner | Tools and use |
| --- | --- |
| Bootstrap host | Bash, Git, curl, tar, gzip, certificates and GNU-compatible shell utilities including realpath, stat, grep, cmp, diff and SHA-256 verification |
| Personal install | AgentCanon CLI, GitHub CLI for Issue and Eval delivery, jq for JSON analysis, RTK for the Codex hook |
| Documents and figures | Pandoc for Markdown and citations, Lychee for links, markdownlint-cli2 with Node.js, OfficeCLI for slides, vl-convert for Vega-Lite |
| Project | Language toolchains, JAX, Quarto projects, browser or diagram exporters, git-annex repositories and container runtimes |
| Explicit providers | [Open Ontologies](../../agent-canon-environment.toml) and external review integrations use their own setup |
| Maintainer checks | Rust and rustfmt follow [rust-toolchain.toml](../../rust-toolchain.toml). The local CI scripts use actionlint, ShellCheck, zizmor, basedpyright, Ruff and pytest. Secret scans use Gitleaks, TruffleHog and detect-secrets. |

GitHub operations use the caller's authentication. The Linux user timer uses systemd.
The installer links skills and roles, merges managed Codex settings and runs RTK's
initializer with the existing hooks. `container-state/global-links.tsv` records
the managed links. `status` reports the runtime root and source synchronization.

## Evaluation and archive route

Main CI runs the native evaluator on the standard runner and saves its versioned
artifact. The archive owner validates provenance and the original bytes.
Issue publication receipts are staged body-free in the host external spool and
published only under the selected source repository. Raw feedback and foreign
repository data remain local. Private knowledge and legacy volume migration
require their explicit archive owner's decision; no automatic export.

## Cleanup and user movement

Uninstall removes only its owned links and scheduler configuration, preserving
legacy state and user files. Project resources remain project-owned.

## Related owners

- [Native evaluation](../../agents/skills/agent-eval-accumulation.md)
- [Archive ownership](runtime-log-archive.md)
- [Optional tool environment](../../CONTAINER_OPERATIONS.md)
