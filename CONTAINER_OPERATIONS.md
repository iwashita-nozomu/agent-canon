# Container Operations Rulebook

<!--
@dependency-start
contract agent-runtime
responsibility Defines the standalone shared AgentCanon tool container and its host boundary.
upstream design documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime design
upstream design documents/runtime/bootstrap-runtime.md user lifecycle contract
upstream implementation bootstrap/container/image/Dockerfile shared tool image
upstream implementation tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs container controller
downstream implementation tools/runtime/dispatch/agent-canon/tests/bootstrap_runtime_native.rs lifecycle validation
@dependency-end
-->

The retained AgentCanon runtime is only for legacy internal evaluation and archive publication. Host-side distribution, native tools and Codex do not require a resident. Projects own their development, builds, tests, GPU and Compose.

## Operating boundary

Use [host bootstrap](documents/runtime/bootstrap-runtime.md#one-command-family). The [activation boundary](documents/runtime/bootstrap-runtime.md#hostcontainer-activation-boundary) owns host Docker/Git/credentials, offline resident tools, and exact read-only target mounts. The [resident identity contract](documents/runtime/bootstrap-runtime.md#resident-storage-and-identity) owns storage. No workspace, home, SSH agent or Docker socket mount.

For a home install, `container-state/global-links.tsv` under the control root's `.runtime/` associates managed links with exact targets; uninstall preserves unmatched or foreign links. Bootstrap assumes the Docker CLI/daemon is available and returns its actual exit code and stderr; do not add version, daemon, buildx, context, architecture, rootless or identity preflights.

## Shared image and resident container

The [image definition](bootstrap/container/image/Dockerfile) is the sole build. Its GDB and Valgrind packages support [C++ debugging](documents/design/cpp-debugging.md); their presence grants neither ptrace nor a new dispatch path. See [resident identity, limits and reuse](documents/runtime/bootstrap-runtime.md#resident-storage-and-identity).

[Manifest quotas](bootstrap/host/manifest.toml) permit LRU GC of completed, unpinned, owned state at 80%; preserve active tasks, current generations, unpublished spools and pre-existing Docker resources. Observe affected labels, digest, limits, mounts, health and removal evidence around resource-changing lifecycle operations, not ordinary tool calls. Use exact owned IDs, never `docker system prune`.

## Build and installation

Build inputs and downloads belong to the [image definition](bootstrap/container/image/Dockerfile), dependency manifest and image receipt. The runtime exchange is the writable bind for sanitized task requests/responses and I/O; it validates owner, mode, nonce and deadline. Keep control manifests, credentials, Git metadata and archive state outside that exchange.

## Target and mount rules

Register an exact, resolved project checkout once; reuse it until its root or access changes. Selection and [generation transitions](documents/runtime/bootstrap-runtime.md#targets-generations-and-failure-recovery) are not new write authority. Use the [tool's typed write boundary](documents/runtime/bootstrap-runtime.md#one-command-family); no home/workspace roots or unresolved symlinks.

## Command compatibility

See [typed routes](documents/runtime/bootstrap-runtime.md#tool-routes-and-compatibility) and the [tool guide](documents/tools/README.md#public-command-routes). Verified schema-v2 parity covers argv, cwd, streams, exit/signal and written paths; an unverified or legacy route remains authoritative, not silently aliased.

## Codex surfaces

See [managed and isolated views](documents/runtime/bootstrap-runtime.md#resident-storage-and-identity). After install/update read back the owned manifest and link targets/digests from a new session. Preserve conflicting entries.

## Evaluation and archive

Follow the [archive contract](documents/runtime/runtime-log-archive.md#collection-contract); collect is resident-side, publication and remote readback are host-side.

## Cleanup and recovery

Run the selected tool/exec directly. A new task does not require installation, discovery, registration, status or teardown. Task completion does not authorize collect, sync, stop, GC or uninstall. For failures use the [recovery contract](documents/runtime/bootstrap-runtime.md#targets-generations-and-failure-recovery). For explicit retirement follow [rebuild cleanup](agents/skills/environment-cleanup.md#rebuild-cleanup) after checking pending delivery, migration and scope.

## Validation

Choose checks by [changed responsibility](documents/runtime/runtime-profiles-and-check-matrix.md#check-matrix); main evals use the [archive route](documents/runtime/runtime-log-archive.md#main-change-eval-collection).

## Ownership and issues

See [runtime ownership](documents/runtime/bootstrap-runtime.md#related-owners) for the separate lifecycle and distribution issues.
