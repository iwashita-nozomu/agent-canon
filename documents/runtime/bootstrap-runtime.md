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

Use `sync --install-root <install-root>` for source/native updates and archive
delivery. The Linux/WSL systemd user timer invokes that host operation; no
resident is created. Without systemd, sync is explicit. Use the selected
native evaluator and [archive owner](runtime-log-archive.md), instead of
bootstrap, for evaluation and publication.

## Install source transition

Update and sync advance the installed source using `origin/main`. They update
the managed native release and links without modifying project checkouts.
Source synchronization failure does not discard pending archive records.

## What is installed and where

Host installation manages exact skill/role/config links, the installed
native command, and all registered external skills on install/update. Source
sync refreshes external skills when the installed source advances. Preserve personal
configuration, unrelated links, login and session state. The legacy filename
`container-state/global-links.tsv` remains the distribution link record;
nothing under it is a managed execution service.

## Resident storage and identity

The resident controller and image publication workflow are retired.
Status reports whether a legacy host state record exists, not whether an old
daemon is running. Normal install/update/status/uninstall/sync does not access
old Docker resources, migrate volumes, or clear old pending files.

## Targets, generations, and failure recovery

There is no target registration, task lease, shared image generation or rollback
API. Old volumes and original evidence remain unchanged. If an owner explicitly
requests migration, use the previously installed revision and the canonical
archive owner to export only that data and verify remote readback before any
separate cleanup. Do not invoke generic Docker prune.

## Tool routes and compatibility

Use native CLI commands from their owning environment. The catalog is a
discovery index. Do not restore old bootstrap exec/tool/eval/task wrappers.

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
