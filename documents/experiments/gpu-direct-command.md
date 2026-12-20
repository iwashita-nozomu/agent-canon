# Optional provider-independent GPU command admission

<!--
@dependency-start
contract design
responsibility Defines the optional GPU admission adapter; ordinary Docker execution is owned by the GPU skill.
upstream design ./gpu-admission-r5-source-packet.md canonical GPU discovery, occupancy, reservation, and plan ownership
upstream design ./gpu-admission-r5-nvidia-visibility.md strict NVIDIA topology and full UUID evidence boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/execution_resource_plan.rs canonical NVIDIA evidence, BUSY/UNKNOWN/FREE classification, UUID lock, and admission receipt owners
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/gpu_command_admission.rs direct admission composition, immutable plan, exact environment, execution lifecycle, and release owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/managed_experiment.rs optional managed provider adapter
downstream implementation ../../tools/validation/ci/runners/run_gpu_container.sh single-entry Docker injection adapter with internal CDI/all selection
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/direct_gpu_native.rs fake NVIDIA, race, environment, lifecycle, and provider-independence acceptance tests
downstream implementation ../../tests/tools/test_run_gpu_container.py Docker argv, route selection, and exact environment acceptance tests
downstream design ../../agents/skills/gpu-execution.md route selection and operator workflow
@dependency-end
-->

## Applicability

Use this adapter only for explicit reservation. Otherwise
[gpu-execution](../../agents/skills/gpu-execution.md) runs the configured
project command directly and diagnoses that route only on relevant failure.
The optional route below does not alter ordinary execution.

## Purpose

The adapter composes canonical NVIDIA evidence, occupancy closure and full-UUID
locks from `execution_resource_plan.rs`. It can run arbitrary argv without a
managed provider or experiment registry, topic, cases, snapshot and coverage.

## Route selection

When reservation is required for an arbitrary argv without a managed experiment
lifecycle, use the provider-independent admission adapter:

```text
agent-canon run-gpu-command \
  --gpu-count 1 \
  --min-free-memory <bytes> \
  -- <argv...>
```

Use `tools/bin/agent-canon run-managed-experiment` only when the request needs managed topic/registry identity,
case expansion, source snapshotting, provider-owned artifact schemas, lifecycle result schemas,
or completion coverage. Provider discovery and provider contract validation are therefore
conditional on managed mode only.

## Admission state machine

For candidate set $C$, requested cardinality $k$, and minimum free memory $m$, direct
execution follows this one-way state machine:

```text
strict nvidia-smi -L
  -> full physical/MIG executable leaves
  -> fresh structured observation S0
  -> BUSY/UNKNOWN/FREE closure
  -> memory-qualified candidate set E
  -> full-UUID flock transaction
  -> distinct post-lock observation S_lock
  -> race and memory validation
  -> immutable command/resource plan
  -> exact child environment
  -> shell=False child launch
  -> transitive descendant quiescence
  -> lock release
```

Let $L(T)$ be the executable leaves of strict topology $T$. Admission requires

$$
C \subseteq L(T_0) \cap L(T_{lock})
$$

and defines

$$
E = \{u \in C \mid state_0(u)=FREE \land free_0(u) \ge m\}.
$$

The reservation must produce a set $R \subseteq E$ with $|R|=k$, one unique full UUID lock
identity and reservation identity per selected unit. Immediately before launch, every
$u \in R$ must still satisfy

$$
state_{lock}(u)=FREE \land free_{lock}(u) \ge m.
$$

Any BUSY, UNKNOWN, missing, topology-changed, visibility-changed, memory-insufficient, lock-busy,
or stale observation is a typed preflight failure. UNKNOWN is never treated as FREE.

## Identity and topology rules

Only full opaque `GPU-...` / `MIG-...` executable leaf IDs are valid; a GPU
with MIG children contributes only those children. Compare both structured
observations against topology; abort on a MIG or join change. Caller
visibility can restrict, not widen, selection. Conflicting CUDA/NVIDIA sets
abort. Preserve the shared `/var/lib/agent-canon/runtime` lock namespace.

## Immutable plan and exact environment

The command/resource plan is written and fsynced before selected child visibility is
materialized. It binds argv, cwd, candidate inventory fingerprint and MIG joins, initial and
post-lock observation events, BUSY/UNKNOWN/FREE states, selected memory, every reservation ID,
every lock device/inode identity, and the admission fingerprint.

The child environment is derived only from that frozen plan. For selected ordered UUID list
`U`, both variables are exactly `U`:

```text
CUDA_VISIBLE_DEVICES=<full UUID list>
NVIDIA_VISIBLE_DEVICES=<same full UUID list>
JAX_PLATFORMS=cuda
XLA_PYTHON_CLIENT_PREALLOCATE=false
XLA_PYTHON_CLIENT_ALLOCATOR=platform
XLA_PYTHON_CLIENT_USE_CUDA_HOST_ALLOCATOR=false
```

`JAX_PLATFORMS=cuda` makes a missing JAX GPU backend fail instead of silently accepting a CPU
backend. The adapter never converts UUIDs to integer indices. Sensitive inherited environment
values are cryptographically bound in fingerprints without being written in plaintext.

## Docker injection

The Docker adapter injects devices but does not choose or lock them:

```text
bash tools/validation/ci/runners/run_gpu_container.sh \
  --image <image> [--name <name>] -- <argv...>
```

It checks the six admitted values, then reads `docker info`
`DiscoveredDevices` from the connected daemon. No caller device/runtime
selector, client CDI files, local `nvidia-ctk`, ordinal translation, partial CDI
or execution retry. Use one `--device nvidia.com/gpu=<uuid>` per selected identity
in order only if every exact name appears; otherwise use `--gpus all`. Missing,
unreadable, partial, all-only or index-only inventory takes that fallback.

One `docker run` gets all six exact `-e NAME=VALUE` settings, including the
selected UUID visibility even with all injection. The container imports JAX
only after start and requires `jax.default_backend() == "gpu"`.

## Child lifecycle and lock retention

Launch argv with `shell=False`, `start_new_session=True`; on Linux become subreaper.
Track descendants by PID/start identity, ancestry, group, session and new
adoption, excluding pre-existing children. Send no signal. After spawn,
retain diagnostics/procfs/fsync/restoration errors and continue observing.
Release only after root exit and proven descendant quiescence. Attempt close
once; ambiguous/incomplete release is a typed failure, never a retry.

## Exit and evidence contract

A successfully launched child retains its raw return code. The CLI maps a signal return to the
conventional `128 + signal` process exit domain and otherwise returns the child exit code.
Internal admission/adapter failures return `125`.

The output directory is append-once and contains:

| File | Contract |
| --- | --- |
| `gpu_command_plan.json` | Immutable pre-launch command/resource plan |
| `gpu_command_environment.json` | Exact selected visibility and JAX policy, without secret values |
| `stdout.log` | Exact child stdout bytes |
| `stderr.log` | Exact child stderr bytes |
| `gpu_command_result.json` | Exit, timestamps, hashes, lifecycle, visibility, descendant, and release evidence |
| `gpu_command_failure.json` | Typed failure, launch/quiescence state, and release state |

Direct-mode evidence explicitly records `managed_provider_required=false`.

## Validation

Provider-independent fake tests:

```text
cargo test --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml --test direct_gpu_native
python3 -m pytest tests/tools/test_run_gpu_container.py -q
```

Validation of this optional adapter imports JAX only inside the admitted child:

```text
agent-canon run-gpu-command \
  --gpu-count 1 \
  --min-free-memory 2147483648 \
  -- python3 -c \
  'import jax; assert jax.default_backend() == "gpu"; print(jax.devices())'
```

A real Docker smoke of the optional adapter uses the same wrapper invocation on both
CDI-capable and all-only hosts:

```text
agent-canon run-gpu-command \
  --gpu-count 1 \
  --min-free-memory 2147483648 \
  -- bash tools/validation/ci/runners/run_gpu_container.sh \
  --image <canonical-image> -- python3 -c \
  'import jax; assert jax.default_backend() == "gpu"; print(jax.devices())'
```

A GPU-heavy test or benchmark requiring reservation uses the same adapter, for example:

```text
agent-canon run-gpu-command \
  --gpu-count 1 \
  --min-free-memory 8589934592 \
  -- python3 -m pytest tests/gpu/test_heavy_backend.py -q
```

Acceptance requires both fake NVIDIA coverage and real-device evidence for claims that depend on
CUDA/JAX runtime behavior. Static tests, CPU-only tests, and a machine without `nvidia-smi` do not
constitute real GPU verification; closeout must record `gpu_validation_blocker=<reason>` for the
unverified claims.
