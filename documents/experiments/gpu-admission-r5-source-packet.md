# AgentCanon GPU admission R5 source packet

<!--
@dependency-start
contract design
responsibility Records the reviewed GPU admission and managed-run handshake.
upstream design ../runtime/runtime-profiles-and-check-matrix.md validation routing
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/execution_resource_plan.rs admission owner
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/managed_experiment.rs managed-run composition root
@dependency-end
-->

NVIDIA XML topology、PID結合、UNKNOWN伝播の詳細は
[NVIDIA visibility boundary](gpu-admission-r5-nvidia-visibility.md) を参照します。
この参照は選択済みR5 strict admissionの詳細であり、通常GPU経路の追加gateではありません。
固定入力による parser 検証の説明と manifest は
[NVIDIA parser fixtures](../../tests/fixtures/nvidia/README.md) を参照します。

## 目的と境界

この packet は、review で `APPROVE` された GPU/MIG admission と managed-run
handshake の実装正本です。AgentCanon の managed-run 実装は親の
`ExperimentRunner`、Dockerfile、topic の Python module に import 依存しません。
generic runner lifecycle は外部 CLI が所有し、AgentCanon は request/result artifact、
admission、検証、terminal evidence、closeout の境界だけを所有します。

Hook wrapper schema と plan artifact schema はこの packet の変更対象ではありません。
PostToolUse GPU projection は `execution-resource-plan-projection/v2` とし、admission
field を `runtime_identity_fingerprint` に改名します。`pstree` は capability detection と
bounded diagnostic に限り、proc が完全なら `pstree` 不在でも admission を継続します。

## Default devcontainer boundary

An optional GPU contract, not a default startup requirement. Choose
`.devcontainer/gpu-admission/devcontainer.json` and `.devcontainer/gpu-admission.sh`
explicitly; default has no host sudo, system group, reservation or GPU request.

## Devcontainer GPU-admission profile composition

[#521](https://github.com/iwashita-nozomu/agent-canon/issues/521) selects
`gpus: all`, `DEVCONTAINER_GPU_MODE=enabled`, `DEVCONTAINER_GPU_REQUEST=all`,
`AGENT_CANON_RUNTIME_ROUTE=MANAGED_CONTAINER`. No `group_add`, sudo, system
group, session refresh or supplementary GID variable. CPU runs require no GPU
route or probe.

For a GPU request, route plus `/proc/self/ns/pid` identify only the current
namespace. They do not prove host inventory or PID translation; unresolved
PID/UUID joins remain `UNKNOWN`. Project runtime owns
`/var/lib/agent-canon/runtime/locks`, not bootstrap's `.runtime`. Do not read
unprovisioned shared-runtime receipts or change existing lock/readback,
quiescence, completion and R5 runner semantics.

## GPU/MIG の証拠と状態

- XML の topology/process hierarchy が physical UUID と MIG UUID の唯一の binding authority です。
- `query-compute-apps` は XML PID へ一意に join できた場合だけ memory/name の補助です。
  join が ambiguous または unavailable でも、XML が完全な unit を UNKNOWN へ落としません。
- 各 caller allocation unit は `BUSY`、`UNKNOWN`、`FREE` のいずれかです。`FREE` だけを
  eligible とし、`UNKNOWN` は選択しません。
- MIG の unknown は MIG と physical parent を、physical の unknown は physical と
  descendants を UNKNOWN に閉じます。XML binding が不明なら caller allocation 全体を
  UNKNOWN にします。
- physical holder は physical と全 descendants を、MIG holder は MIG と physical parent
  を占有として扱います。integer index、UUID prefix、CPU fallback は admission route にありません。

## process ancestry

admission の process root は `(pid, starttime, pid namespace, cgroup)` です。holder と
ancestor は `/proc/<pid>/stat` の starttime、`stat` と `status` の PPid 一致、namespace、
cgroup を検証します。cycle、bounded depth、read race、PID reuse、namespace/cgroup の
不一致は typed fail-closed です。admission probe は signal/kill を送信しません。

## fingerprint と順序

Snapshot hash identifies content; event ID establishes freshness even for unchanged
contents. Combine fresh lock-held observation, reservation receipt/device/inode,
and full selected UUIDs. Allocation, plan, exact environment, context, result
and terminal evidence share the composite; terminal append does not change it.

Managed route: S0 → candidate → UUID lock → fresh S_lock → XML/PID validation →
composite → frozen plan → exact CUDA/NVIDIA env → admitted provider → terminal →
release. The [direct adapter](gpu-direct-command.md) shares observations, lock
and plan, without provider coverage. Keep locks through quiescence and coverage;
missing CLI, corrupt result, schema or fingerprint mismatch and missing proof
are typed failures.

## 固定 CLI handshake

実行は shell なしの `subprocess` で次を起動します。

```text
executable = experiment-runner-admitted
argv       = [experiment-runner-admitted, --request, <path>, --result, <path>]
request    = agentcanon-managed-run/v1 (provider field: schema)
result     = agentcanon-managed-run-result/v1 (provider field: schema)
```

CLI identity、argv、request fingerprint は receipt に束縛します。別の `--version`
ToolCall は行いません。request は provider の approved v1 wire field と、request
fingerprint に含まれる AgentCanon metadata extension から構成します。

| field | 内容 |
| --- | --- |
| `schema` | `agentcanon-managed-run/v1` |
| `run_id` | managed context の run identity |
| `task` | `module` と `callable`。parent process は module を import しない |
| `cases` | provider task に渡す case。argv と canonical entrypoint は各 case に保持 |
| `environment` | admitted 後の exact environment |
| `capacity` | provider の `max_workers`、host memory、`gpu_devices` |
| `resource_estimate` | host memory、GPU count、GPU memory、GPU slots |
| `selected_gpu_ids` | provider v1 の selected device field |
| `fingerprint` | provider canonical request 内容 hash。metadata の admission composite を含む |
| `metadata` | AgentCanon の admission/plan/source/lifecycle references。provider v1 の拡張 field |

result は `schema`、`request_fingerprint`、`run_id`、`worker_pid`/`worker_pids`、provider
`lifecycle`、`quiescence`、`exit`/`exit_code`/`error`、`completions` を持ちます。lifecycle
の `quiescence_complete`、`completion_coverage_complete`、`direct_children_quiescent`、
`descendant_quiescence`、cleanup failure、worker/process-group IDs を実値で検証します。
result に AgentCanon 独自の `admission_fingerprint` や `result_fingerprint` は要求しません。

provider identity は次の merged ExperimentRunner source snapshot に固定します。consumer は
request の `metadata.agentcanon_provider_contract` と managed-run receipt の
`provider_contract` にこの値を記録し、request fingerprintへ含めます。AgentCanon は provider
をimport/installせず、監査時にこのidentityと実行環境のconsole scriptを照合します。

| item | value |
| --- | --- |
| repository | `https://github.com/iwashita-nozomu/experiment-runner` |
| merged commit | `71b3630266151703bdf88b11741b7492eca92fb4` |
| contract | `documents/experiment-runner-admission.md` |
| contract SHA-256 | `2de2b63aac3076e6aacdf1ff10b2c35a0235e835504aeff2db92a7750a720d85` |
| invocation | `experiment-runner-admitted --request <path> --result <path>` |

provider v1 は opaque GPU/MIG identifier を `selected_gpu_ids` と
`capacity.gpu_devices[].gpu_id` に保持します。AgentCanon は admission で確定した
non-empty identifier の順序と重複禁止を検証し、その値を整数 ordinal へ変換せず wire
へ転送します。provider は transport identity と scheduler の内部 numeric key を分離して
扱うため、consumer が UUID を整数へ再解釈することはありません。`task.callable=main`
は provider の argv adapter で実行され、parent process は topic module を import しません。

## 検証と成果物

Owner tests cover ambiguous XML joins, proc race/PID reuse, UNKNOWN
closure, composite components, no pre-freeze visibility, no probe signals,
and complete proc evidence without `pstree`. Fake CLI tests must not depend
on local provider checkout or `PYTHONPATH` fallback. Static evidence is not
GPU evidence; record `gpu_validation_blocker=<reason>` when necessary.
