# Container Operations Rulebook

<!--
@dependency-start
contract agent-runtime
responsibility Clarifies the project-owned container and optional developer image boundary.
upstream design documents/runtime/bootstrap-runtime.md host distribution contract
upstream implementation bootstrap/container/image/Dockerfile optional developer tool environment
@dependency-end
-->

## Operating boundary

AgentCanon does not operate containers for projects or itself. The project owns
Compose/Make, GPU, dependencies and its execution. Use native Codex and selected
tools directly; bootstrap only distributes instructions, skills, roles and native
commands.

## Shared image and resident container

The optional [developer image](bootstrap/container/image/Dockerfile) is an
environment-audit input, not a resident service. It has no required activation,
healthcheck, publication CI, or project runtime integration.

## Cleanup and recovery

Old Docker resources and volumes are not opened or modified by the current
distribution. An explicitly authorized migration uses the previous installed
revision, the exact archive owner and byte-level remote readback. Keep pending
or unknown data intact; no broad Docker prune.

## Validation

Use the project's own tests or the native tool's checks in the owning
environment. Validate archive delivery through the existing archive owner.
