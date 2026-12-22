<!--
@dependency-start
contract design
responsibility Defines stable runtime-log repository identity, preflight, append-only snapshot publication, legacy import, retention boundary, and readback.
upstream design ../rule/README.md document naming and Japanese-content rule
upstream design ../runtime/runtime-log-archive.md reader-facing runtime-log consumer contract
upstream design ../runtime/runtime-log-archive-migration.md legacy import and migration owner
upstream design ../../agents/internal-routines/design-implementation-correspondence.md universal design-to-implementation correspondence
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs stable identity and remote normalization
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/agent_canon_source_root.rs source-root resolution
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs logical archive paths
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs archive transaction, snapshot, publication, legacy import, and readback
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/runtime_log_archive_native.rs exercises native archive lifecycle behavior
@dependency-end
-->

# Runtime Log Repository Lifecycle

## Reader Map

この文書は、AgentCanon runtime log の source identity、source root、stable branch、snapshot、concurrency、legacy import、retention、外部 preflight、内部 sync transaction、remote readback を一つの lifecycle contract として定義する設計正本です。先に owner boundary と state model を読み、次に preflight と内部 transaction の分離、identity override、snapshot/concurrency、legacy/retention の順に確認します。#4 の policy と #461 の consumer adapter の所有分割は外部固定証跡として参照し、`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs` と [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md) の exact link と clause trace で検証します。

## Responsibility / Owner Boundaries

| 責務 | owner | AgentCanon #461 の境界 | 証跡 (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`) |
| --- | --- | --- | --- |
| archive policy、stable branch policy、merge attributes、legacy inventory、retention/deletion authority | 外部 `agent-canon-log` PR #4 | policy/schema/retention を推測・複製しない | [PR #4](https://github.com/iwashita-nozomu/agent-canon-log/pull/4)、[merge 9f101301](https://github.com/iwashita-nozomu/agent-canon-log/commit/9f10130184539beaebe8991bbcfb5665d476fbe5) |
| source identity / remote relationship | `log_repository_identity.rs` と外部 policy | normalized remote-derived identity と override の一致を検証し、remote を provenance として保持する | `normalize_remote`, `stable_source_repository_id`, `source_repository_id_for_write` |
| source root / logical archive paths | AgentCanon source-root/path owners | path は durable locator、実体は runtime resolve | `agent_canon_source_root.rs`, `eval_archive_paths.rs` |
| operator preflight | `runtime-log-archive-git` の `ensure`, `status`, `check-clean` | archive clone、fetch、branch、dirty state を準備・観測する。publication transaction は開始しない | CLI parser と `archive_status_summary` |
| internal sync transaction | `runtime-log-archive-git` | stage→snapshot→commit→compare/rebase/push→readback の順序を実行する | `prepare_archive_transaction`, `stage_archive_paths`, `publish_prepared_archive`, `_compare_and_push`, `_verify_remote_archive_readback` |
| 旧ログ保持 | agent-canon-log | 既存ログを保持し、移行・削除を通常同期に含めない | [移行履歴](../runtime/runtime-log-archive-migration.md) |
| design/implementation correspondence | [agents/internal-routines/design-implementation-correspondence.md](../../agents/internal-routines/design-implementation-correspondence.md) | clause fingerprint、target/validation digest、forward/reverse review を要求する | DIC routine |

## Exact Data / State Model

### Stable identity, root, and branch

```text
SourceIdentity {
  source_repository_id: StableId
  source_remote: NormalizedNetworkRemote
  source_remote_name: string
  override_present: boolean
  relationship_status: validated|override_with_remote_evidence|blocked
}
ArchiveContext {
  source_root: LogicalSourceRoot
  canon_root: LogicalCanonRoot
  archive_root: RuntimeResolvedPath
  log_branch: "logs/" + source_repository_id
  source_head: GitOid
  remote_ref: GitOid?
}
Snapshot {
  snapshot_id: ContentDigest
  source_paths: sorted list<LogicalLocator>
  source_bytes_sha256: map<LogicalLocator,Sha256>
  destination_paths: sorted list<LogicalLocator>
  index_digest: Sha256
  cursor_digest: Sha256
  projection_digest: Sha256
}
PreparedTransaction {
  transaction_id: ContentDigest
  preflight_ref: Ref
  staged_snapshot: Ref
  commit_oid: GitOid?
  compare_result: equal|fast_forward|needs_rebase|collision|blocked
  push_result: not_attempted|pushed|rejected|retryable
  readback: Ref
}
```

`source_repository_id` は filesystem path、branch name、chat text から推測しない。通常は network remote の normalized value から `stable_source_repository_id` を得る。`normalize_remote` は network identity の host/path を trim、casefold、`.git` 除去して readable prefix と digest suffix の stable id にする。local/file remote は source identity として拒否する。

`AGENT_CANON_SOURCE_REPOSITORY_ID` は validated override である。空でない場合、値は正規表現 `[a-z0-9][a-z0-9.-]{0,95}` に完全一致し、`source_repository_id_for_write` が network remote から再計算した identity と一致する場合だけ publication identity になる。override は path inference の代替ではなく stable id の明示的 authority であり、remote-derived identity と同じ値でなければならない。`AGENT_CANON_SOURCE_REPOSITORY_REMOTE`、または `AGENT_CANON_SOURCE_REPOSITORY_REMOTE_NAME`（既定 `origin`）から解決される remote は、override 使用時も provenance と branch/remote relationship の readback に残す。override が remote-derived id と一致しない、remote が読めない、または relationship を検証できない場合は `source_repository_id_mismatch` / `source_remote_required` として publication を開始しない。hot path の `unidentified-source` は read-only fallback であり、write route の identity には使わない。

### External operator preflight and internal sync transaction

外部 operator preflight と内部 publication transaction は別 state machine である。

| stage | actor | effect | 次の内部 transaction |
| --- | --- | --- | --- |
| `ensure` | operator/adapter preflight (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`) | archive clone を解決し、必要なら fetch し、`logs/<stable-id>` を選択する | `prepared` へ渡せる。snapshot/commit/push はしない |
| `status` | operator read-only preflight (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`) | clone/root/branch/dirty/foreign state を観測する | mutation はしない |
| `check-clean` | pre/post gate | expected branch と clean/archive artifact state を確認する | fail 時は transaction を開始・完了扱いしない |
| `prepared` | internal transaction entry | preflight ref、remote ref、branch、lock を固定する | `stage` |
| `staged` | internal sync | append-only destination と index/cursor/projection を stage する | `snapshot` |
| `snapshotted` | internal sync | immutable source bytes、size/hash、report digest を固定する | `commit` |
| `committed` | internal sync | staged tree を non-empty commit にする | `compare/rebase/push` |
| `compared` | internal sync | remote ref/tree と compare し、必要なら bounded rebase する | `push` または retry/blocked |
| `pushed` | internal sync | force なしで expected stable branch へ push する | `readback` |
| `read_back` | internal sync | commit/tree/index/cursor/projection/remote ref を再取得・照合する | `accepted` または `retained` |

内部 transaction の immutable order は次であり、省略・入替え・preflight の混入を許さない。

```text
stage → snapshot → commit → compare/rebase → push → readback
```

実装上の `sync` は `ensure` 相当の準備の後、`prepare_archive_transaction`、`stage_archive_paths`、snapshot/report routines、`publish_prepared_archive`、`_compare_and_push`、`finalize_hook_spool_readback` をこの順に組み合わせる。`ensure` と `status` を内部 transaction の publication stage、または commit/push の代替として記録してはならない。

### Snapshot and concurrency

snapshot は source bytes を size/hash 付きで一度読み、同一 source が変われば `spool_snapshot_changed` として停止する。report bundle は content-addressed `snapshot_id`、destination は `run_id/snapshot_id`、同一 digest の再送は idempotent、異なる bytes の同一 logical destination は collision として保持する。複数 writer は publication-attempt lock と remote compare/rebase を使い、force push、silent overwrite、mutable mirror を使わない。non-fast-forward は retryable、collision/readback mismatch は retained/blocked であり source spool/report を削除しない。

### Legacy and retention

AgentCanon は旧ログの移行・削除を実行しない。既存ログと履歴の保持・移行は agent-canon-log の責務である。2026-05-25 の旧 source-tree ログ移行は実施済みであり、42 branch の inventory は移行を許可しない過去の観測記録である。通常の起動・同期・評価でこの固定 inventory を再取得・検証する必要はない。移行が別途必要なら対象・元 head・保存先を確認し、明示的な権限に基づき転送・readback してから処置する。旧ログの削除は自動化しない。

## Invariants

- `RL-001` source identity は validated network remote または validated `AGENT_CANON_SOURCE_REPOSITORY_ID` override とし、path/chat/branch 名から推測しない。override 使用時も remote relationship を readback する。
- `RL-002` source root と archive root は owner resolver が決め、durable artifact は logical locator、absolute path は execution context にだけ置く。
- `RL-003` stable branch は `logs/<stable_source_repository_id>` とし、source id と branch の mismatch は blocked である。
- `RL-004` `ensure`/`status`/`check-clean` は external operator preflight/readback、内部 sync は `stage→snapshot→commit→compare/rebase→push→readback` として state と evidence を分離する。
- `RL-005` snapshot は immutable content-addressed bytes、index/cursor/projection digest、logical destination を持ち、同一 digest のみ idempotent とする。
- `RL-006` duplicate/collision、source mutation、foreign dirty/tree、branch mismatch、readback mismatch は fail-closed で source と既存 archive を保持する。
- `RL-007` concurrent writer は lock と bounded compare/rebase を使い、force push と silent overwrite を許さない。
- `RL-008` push 後に commit/tree/index/cursor/projection/remote ref を readback し、未照合を成功としない。
- `RL-009` #4 policy の stable branch、merge、legacy inventory、retention/deletion authority と #461 consumer adapter の identity/root/snapshot/publication owner を混ぜない。
- `RL-010` 過去の inventory は履歴であり、通常動作の入力にしない。旧ログは authority なしに merge/delete/migrate しない。
- `RL-011` AgentCanon のアーカイブ CLI は旧 source の削除を行わない。
- `RL-012` retention deletion は external policy authority が選択した route でのみ実行し、AgentCanon は missing authority を blocked とする。
- `RL-013` command order、state transition、remote relationship、identity override の変更は既存 snapshot/readback と比較し、design drift を implementation に流さない。
- `RL-014` design handoff は `implementation_targets` と `validation_route` の ordered packet digest を持ち、observed packet が digest と違えば blocked である。
- `RL-015` override/remote relationship の検証および既存ログの保持を維持する。

## Side Effects

preflight の clone/fetch/branch selection は repository state の準備であり、publication ではない。内部 transaction の stage/commit/push は append-only state を変える。既存ログを削除しない。

## Failure Semantics

| failure | state/result | required handling |
| --- | --- | --- |
| invalid override、missing/unreadable remote、override/remote mismatch | `blocked` | identity/remote evidence を修復。publication を開始しない |
| source root/branch mismatch、foreign dirty/tree | `blocked` | unrelated state を混ぜず、正しい preflight へ戻る |
| stage/source snapshot mutation、malformed input | `failed` / `retained` | existing archive と source を上書き・削除しない |
| same destination with different digest | `collision` / `retained` | new snapshot identity または owner repair |
| non-fast-forward | `retryable` | bounded fetch/rebase/compare。force push はしない |
| commit/tree/index/cursor/projection/remote readback mismatch (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`) | `retained` | receipt と source を保持し、exact identity を再検証 |
| 旧ログに別途移行が必要 | `blocked` | 通常の CLI では処置せず、明示的な権限と転送結果を確認する |
| implementation target/validation route packet digest drift ([agents/internal-routines/design-implementation-correspondence.md](../../agents/internal-routines/design-implementation-correspondence.md)) | `blocked` | design routine で packet を再生成・再レビュー |

## Validation / Readback

external preflight の targeted readback:

```bash
tools/bin/agent-canon runtime-log-archive-git repo-key
tools/bin/agent-canon runtime-log-archive-git status --porcelain
tools/bin/agent-canon runtime-log-archive-git check-clean --porcelain
```

internal transaction の readback route (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`):

```bash
tools/bin/agent-canon runtime-log-archive-git ensure
tools/bin/agent-canon runtime-log-archive-git sync --no-push
tools/bin/agent-canon runtime-log-archive-git push
tools/bin/agent-canon runtime-log-archive-git check-clean --porcelain
```

`sync --no-push` は stage/snapshot/commit/compare の local evidence を作るが push/readback success を意味しない。成功判定は push 後の branch/remote ref/commit/tree/index/cursor/projection readback と retained-source check を含む。既存ログの削除は行わない。

## Exact Implementation Links

| design surface | current implementation | current evidence |
| --- | --- | --- |
| stable remote normalization / stable ID / branch | [`tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs`](../../tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs) `normalize_remote`, `stable_source_repository_id`, `source_remote`, `source_repository_id_for_write`, `stable_source_id_from_runtime_env` | case-insensitive `.git` normalization, remote-derived override match, typed missing/mismatch preflight, read-only unidentified fallback, lifecycle identity/branch tests |
| root layout resolution | [`tools/runtime/dispatch/agent-canon/src/agent_canon_source_root.rs`](../../tools/runtime/dispatch/agent-canon/src/agent_canon_source_root.rs) `resolve_source_roots` | standalone/external override tests in the native owner |
| logical spool/archive paths and metadata | [`tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs`](../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs) `repo_log_key`, `hook_event_spool_root`, `log_branch_key`, `agent_canon_git_commit_key`, `mounted_log_archive_root` | runtime path and hook hot-path contract tests |
| operator preflight | [`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`](../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs) CLI `ensure`, `status`, `check-clean`; `archive_status_summary` | branch mismatch, foreign tree, dirty-state tests |
| internal transaction | same file `prepare_archive_transaction`, `stage_archive_paths`, `snapshot_hook_spool_events`, `publish_prepared_archive`, `_compare_and_push`, `_verify_remote_archive_readback` | stage/snapshot/commit/push/ref/tree/blob readback order and retry tests |
| immutable report snapshots | same file `report_snapshot_digest`, `_archive_agent_report_prepared`, `command_archive_agent_report` | content-addressed idempotence and collision tests |
| concurrency | same file `PreparedArchiveTransaction`, `acquire_publication_attempt_lock`, `_rebase_to_remote`, `_compare_and_push` | two-writer retry without force and remote-ref readback test |
| 旧ログ保持 | [移行履歴](../runtime/runtime-log-archive-migration.md) | 既存ログを保持する。通常動作に固定 inventory の再取得を要求しない |
| publication/readback | same file `publish_prepared_archive`, `command_push`, `command_sync`, `finalize_hook_spool_readback` | commit/tree/index/cursor/projection/remote-ref readback evidence |

## Exact #4 / #461 Owner Split

AgentCanon-log PR #4 (merge `9f101301`) owns archive policy, stable branch policy, merge attributes, the exact 42-branch legacy inventory/mapping, and retention/deletion authority. AgentCanon #461 owns the consumer adapter: it resolves source identity/root, validates the optional id/remote override relationship, chooses the policy branch, maintains ignored local archive state, captures immutable snapshots, performs bounded optimistic publication, and fails closed on branch/dirty/readback errors. [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md) remains the reader-facing consumer contract. This design links the external policy artifact instead of copying its schema or retention prose.

## Design-To-Implementation Trace

| clause | current/planned implementation owner | exact file / symbol | reverse mapping rule |
| --- | --- | --- | --- |
| `RL-001` | current identity adapter; external policy authority | `tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs:normalize_remote`, `:source_remote`, `:source_repository_id_for_write`, `:stable_source_id_from_runtime_env` | remote normalization, override match, missing remote, typed preflight, or relationship changes cite RL-001 and #4 evidence |
| `RL-002..RL-003` | current root/path/branch owners | `tools/runtime/dispatch/agent-canon/src/agent_canon_source_root.rs`, `tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs`, `runtime-log-archive-git:build_context` | root marker, logical locator, branch/ref changes cite the relevant clause |
| `RL-004` | current preflight and transaction owner | `runtime-log-archive-git` CLI `ensure/status/check-clean`, `prepare_archive_transaction`, `stage_archive_paths`, `publish_prepared_archive`, `_verify_remote_archive_readback` | any preflight/transaction state or order change must preserve the split and exact sequence |
| `RL-005..RL-006` | current snapshot/archive owner | `runtime-log-archive-git:report_snapshot_digest`, `:snapshot_hook_spool_events`, `:_archive_agent_report_prepared` | bytes, digest, idempotence, collision, or retention-on-failure changes cite clauses |
| `RL-007..RL-008` | current concurrency/publication/readback owner | `runtime-log-archive-git:acquire_publication_attempt_lock`, `:_compare_and_push`, `:_verify_remote_archive_readback`, `:finalize_hook_spool_readback` | lock/retry/force/readback changes require lifecycle evidence |
| `RL-009..RL-012` | external policy | [移行履歴](../runtime/runtime-log-archive-migration.md) | 旧ログ保持、通常同期から移行・削除を分離 |
| `RL-013` | current command/readback owner | `runtime-log-archive-git:command_sync`, `:command_push`, `:command_check_clean`; [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md) | public command/order/remote-readback changes are design drift until reviewed |
| `RL-014` | universal correspondence routine | [agents/internal-routines/design-implementation-correspondence.md](../../agents/internal-routines/design-implementation-correspondence.md) | every implementation target and validation route packet carries ordered list plus digest; observed drift blocks |
| `RL-015` | current identity owner | `tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs:source_repository_id_for_write` | identity validation と保持方針を維持 |

Reverse mapping rule: every changed implementation path, public command, identity field, remote relationship, archive state, branch/ref operation, snapshot field, lock/retry behavior, legacy disposition, retention reference, deletion boundary, or readback field must cite one or more `RL-*` clauses. A current implementation link without clause evidence is incomplete; a planned link is not a claim that production code or tests changed.

## Evidence And Assumption Ledger

| kind | statement | evidence / owner | status |
| --- | --- | --- | --- |
| request contract | stable identity/root/branch/snapshot/concurrency/retention、preflight/transaction split | `RL-001..RL-015` | fixed |
| current state | AgentCanon #461 consumer adapter exists for identity, root, paths, snapshots, locks, bounded push and readback | exact implementation links above; lifecycle tests | checked |
| target state | external policy owns retention/deletion while AgentCanon owns consumer lifecycle and exact readback | [documents/runtime/runtime-log-archive.md](../runtime/runtime-log-archive.md), PR #4 | fixed |
| packet contract | implementation targets and validation route are ordered logical lists with independent canonical digests | `agents/internal-routines/design-implementation-correspondence.md:Record` | fixed |
| assumption | `normalization` means the validated `normalize_remote` procedure and stable id digest in `tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs` | `RL-001`, `log_repository_identity.rs` | explicit |

## Clause IDs

この文書の design clauses は `RL-001` から `RL-015`。identity、immutable snapshot、readback、既存ログ保持および外部 policy owner の境界を維持する。
