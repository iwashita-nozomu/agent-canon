<!--
@dependency-start
contract agent-runtime
responsibility Defines host distribution and the boundary of independent native tools.
upstream implementation ../../bootstrap.sh host distribution entrypoint
downstream implementation ../../bootstrap/host/lifecycle/entrypoint.sh host distribution
downstream design ../runtime/bootstrap-runtime.md user operations
downstream design ../runtime/runtime-log-archive.md archive publication
@dependency-end
-->

# AgentCanon Bootstrap And Tool Environment

See [the host distribution contract](../runtime/bootstrap-runtime.md). Bootstrap
is a host Git/native-release/link maintenance adapter. Each project owns
its own execution and dependency environment; AgentCanon owns no resident,
target registration, task admission, GPU dispatch, or project launcher.

## Top-Level Bootstrap

Install/update/sync distribute canonical instructions, skills, roles and the
native CLI. Start standard Codex directly. External skills are acquired only
when selected. Project execution uses its own Make/Compose or scheduler.

## Bootstrap Manifest

The [host manifest](../../bootstrap/host/manifest.toml) retains archive transport
size limits only; these protect data ingestion, not execution. The optional
[image dependency manifest](../../bootstrap/container/image/dependencies.toml)
belongs to environment audits and native release toolchain selection.

## Container Image

The optional developer Dockerfile may be built explicitly by its owner; native
distribution and CI evaluation never require it. No health daemon, resident
CMD, image generation registry or runtime volume controller is maintained.

## Mount Registry And Generation Transaction

Retired. Preserve original legacy state. Any authorized migration is a separate
operation with the prior installed revision, original source identity and the
existing archive owner. Do not interpret status as permission to cleanup.

## Eval Collection And agent-canon-log

Main CI uses the native role evaluator on a standard runner. Evidence remains
external; the existing archive owner validates source identity, original bytes,
remote ref/tree/blob and retries. Body-free Issue receipt staging uses the
caller-owned host spool without a subprocess launcher. Only receipts for the
selected source repository are automatically archived.

## Tracked Reports Migration

Classify tracked reports as generated output, durable evidence or canonical
source. Archive runtime output only after writers use external storage; read
back source SHA-256, archive commit and remote blob before removing a source
copy in a separately authorized change. Preserve design evidence and raw data
under their owners. Unknown legacy volume contents remain untouched.

## Validation

Verify surviving public host distribution, source synchronization, native
evaluation, and archive readback. Do not retain tests for deleted lifecycle
or dispatch contracts.
