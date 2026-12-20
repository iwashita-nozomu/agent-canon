# AgentCanon GPU admission R5 NVIDIA visibility boundary

<!--
@dependency-start
contract design
responsibility Defines the NVIDIA XML topology, process join, and unit-state boundary.
upstream design ./gpu-admission-r5-source-packet.md fixed R5 admission packet
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/execution_resource_plan.rs NVIDIA and occupancy owners
@dependency-end
-->

## XML topology を正本とする理由

NVIDIA XML topology/process hierarchy alone binds physical/MIG UUID and
parent/child/PID. `query-compute-apps` adds memory/name only after a unique XML
PID join; discard ambiguous or missing joins without making a complete XML
unit unknown.

## unit state

`BUSY` and `UNKNOWN` are excluded; `FREE` needs memory, reservation and
caller-allocation checks. Unknown MIG covers its physical parent; unknown
physical covers its descendants; ambiguous XML binding covers the caller's
whole allocation. Compute-only process lists, partial UUIDs and indices do
not prove absence.

Keep `unknown_gpu_ids` for full observed inventory; `unit_states`/visibility
witness show only allocation scope. Candidate filtering cannot reclassify
out-of-scope units as FREE. `accounted_processes` is history; count only the
active `processes`, `compute_processes`, `graphics_processes` containers.
Missing active scope, permission holes and unknown markers fail closed.

## process identity

各 holder は full opaque UUID、PID、starttime、namespace、cgroup と結び付きます。
`/proc/<pid>/stat` starttime、`stat`/`status` PPid、namespace、cgroup を同じ observation
で検証し、read race、PID reuse、cycle、depth 超過、不一致を typed failure にします。
`pstree -sp` は bounded diagnostic と capability detection だけであり、proc が完全なら
実行継続できます。probe は signal/kill を実行しません。

### WSL の namespace 境界

WSLg system distro PID can be absent from user distro `/proc`. That is not a
free GPU or the same process as a numerically equal PID. `/Xwayland`, type
`G`, memory `N/A` and empty compute-apps do not establish completeness
or permission to share. Proven holder → BUSY; unproven identity → UNKNOWN.
Host-side extensions require real namespace-qualified identity, full UUID
binding, fresh and complete observations; do not smuggle a sharing policy
into an observation fix. See [WSLg architecture](https://github.com/microsoft/wslg#wslg-system-distro)
and [CUDA on WSL](https://docs.nvidia.com/cuda/wsl-user-guide/index.html);
these sources do not prove a given host's capability.

## 実行時の evidence

snapshot 内容 hash は content fingerprint、freshness の判定は event ID で行います。
lock-held fresh observation、reservation receipt、lock inode/device、selected UUID を
composite admission fingerprint に束縛し、その値を plan、exact environment、CLI
request/result、terminal/closeout へ伝播します。
