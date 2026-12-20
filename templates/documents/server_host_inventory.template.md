<!--
@dependency-start
contract reference
responsibility Documents Server Host Inventory Template for this repository.
@dependency-end
-->

# Server Host Inventory Template

ホストの実値は AgentCanon に置かず、必要なら管理元の非公開記録に置きます。

## Reader Map

再構築に必要な根拠の所在を記録します。

- purpose:
- intended reader and decision:
- what this document contains:
- canonical owner / responsibility boundary:
- source, generated, and local inventory surfaces:
- validation/readback command:
- retention and lifecycle cleanup owner:

## Host Summary

- Host id:
- Label:
- Role:
- Host kind:
- OS / kernel:
- Primary user:
- Active groups:

## Container Runtime

- Builder:
- `docker` CLI version:
- `podman` version:
- Docker socket path:
- Docker socket access status:
- `codex` CLI version:
- Python provider and version (only when selected by the host layout):

## Storage Layout

- Bare repo root:
- Shared workspace root:
- Local state root:
- Docker state root:
- Artifact root:

## Mount Inventory

- Path:
  - Filesystem type:
  - Source:
  - Intended use:
  - Risk:

## Git / Mirror

- `origin` target:
- Mirror remote:
- Bare repo hook path:
- SSH / credential note:

## Validation Log

- `uname -a`:
- `id`:
- `df -h`:
- `mount`:
- `docker version`:
- `tools/bin/agent-canon server-readiness --layout <layout.toml>`:

## Gaps

- `Gap:`
- `Decision:`
- `Owner:`
- `Next check:`

## Contract and readback

- owner / responsibility unit:
- dependency and side-effect map:
- failure-cause classification:
- conflict intent / preserved host contract:
- formatter/readback: `tools/bin/agent-canon docs check <path>`（Markdown）
- cleanup command and reconstructibility evidence:
