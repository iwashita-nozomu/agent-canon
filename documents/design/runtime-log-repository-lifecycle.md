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

Use this lifecycle for source identity, snapshots, publication and legacy import. The [consumer route](../runtime/runtime-log-archive.md) owns operator guidance.

## Responsibility / Owner Boundaries

[External #4](https://github.com/iwashita-nozomu/agent-canon-log/pull/4) owns branch/merge/legacy inventory, retention and deletion policy. AgentCanon #461 resolves identity and paths, owns distinct preflight/append-only transaction, and only enforces the external authority at the declared legacy boundary. The [DIC routine](../../agents/internal-routines/design-implementation-correspondence.md) owns clause/packet fingerprints and forward/reverse evidence.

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

Compute stable identity from network remote host/path normalized by trim, casefold and `.git` stripping, with readable prefix + digest suffix; reject local/file remotes and never infer from path/chat/branch. Validate nonempty `AGENT_CANON_SOURCE_REPOSITORY_ID` by exact `[a-z0-9][a-z0-9.-]{0,95}` and equality to the recomputed remote identity. Preserve remote evidence resolved from `AGENT_CANON_SOURCE_REPOSITORY_REMOTE` or `AGENT_CANON_SOURCE_REPOSITORY_REMOTE_NAME` (default `origin`). Missing, unreadable or mismatched identity/relationship blocks publication (`source_repository_id_mismatch` / `source_remote_required`); `unidentified-source` is read-only only.

### External operator preflight and internal sync transaction

`ensure` can resolve/fetch a clone and select `logs/<stable-id>`; read-only `status` reports root/ref, dirty and foreign state; `check-clean` gates branch/artifact state pre/post. None substitutes for publication. Freeze preflight and remote refs, lock and branch before staging. Transaction order: **stage** append-only destinations/index/cursor/projection → **snapshot** immutable bytes/size/hash/report digest → **commit** nonempty staged tree → **compare/rebase** exact remote ref/tree, bounded retries → **push** non-force expected branch → **readback** commit/tree/index/cursor/projection/ref before acceptance; otherwise retain relevant source/evidence.

### Snapshot and concurrency

Abort changing source as `spool_snapshot_changed`. Reports use content-addressed `snapshot_id` at `run_id/snapshot_id`. Identical digest is idempotent; differing bytes at the same destination are collision, not overwrite. Use publication-attempt lock and bounded rebase; preserve spool/report on collision or failed readback.

### Legacy and retention

The pinned [read-only inventory](https://github.com/iwashita-nozomu/agent-canon-log/blob/9f10130184539beaebe8991bbcfb5665d476fbe5/docs/migration/legacy-inventory.json) at `9f101301` records `legacy_branch_count` and `observation_snapshot.remote_log_ref_count` = 42, `legacy_branches` 42 name/count/digest/head/tree rows and `legacy_to_stable` 42 keys mapped to `logs/github.com-iwashita-nozomu-agent-canon-log-b748513d5bba954b360f59d7` / `authority_required`. `main_legacy_import.count=26` is a different preservation observation. `mode=read_only` with three blockers authorizes no migration/deletion. [Verifier](../../tools/runtime/dispatch/agent-canon/src/log_policy.rs) separates network retrieval from deterministic digest/inventory readback. Any migration uses the [legacy import route](../runtime/runtime-log-archive-migration.md) with dry-run manifest, explicit authority and exact remote readback.

Only `import-legacy`/ `import-eval-results` accept `--delete-source`, and only with explicit operator and external policy authority. Create `LegacyImportPlan` and append-only `legacy-import/import-index.jsonl`, then verify immutable copy, mapping, digest, inventory, commit/tree/index and remote push/ref/blob before deleting mapped sources alone. Retain source on every failure; normal sync/archive/push/ensure/status/check-clean carry no such authority.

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
- `RL-010` exact 42 legacy branch preservation/inventory/mapping evidence は #4 artifact の read-only observation として保持し、authority なしに merge/delete/migrate しない。
- `RL-011` `--delete-source` は legacy import-only の explicit authority boundary であり、copy/readback/inventory/commit 後だけ mapped source に適用する。
- `RL-012` retention deletion は external policy authority が選択した route でのみ実行し、AgentCanon は missing authority を blocked とする。
- `RL-013` command order、state transition、remote relationship、identity override の変更は既存 snapshot/readback と比較し、design drift を implementation に流さない。
- `RL-014` design handoff は `implementation_targets` と `validation_route` の ordered packet digest を持ち、observed packet が digest と違えば blocked である。
- `RL-015` current implementation が override/remote relationship の検証、legacy copy/readback/inventory/commit 後の deletion order、または explicit authority boundary を満たさない場合、contract を緩和せず design drift として blocked にする。実装差異は override validation や deletion order の省略理由にならない。

## Side Effects

Operator preflight can change the archive clone/ref but cannot publish a snapshot. Only the internal transaction appends archive data, and only authorized legacy import can delete mapped source after readback.

## Failure Semantics

| failure | state/result | required handling |
| --- | --- | --- |
| invalid override、missing/unreadable remote、override/remote mismatch | `blocked` | identity/remote evidence を修復。publication を開始しない |
| source root/branch mismatch、foreign dirty/tree | `blocked` | unrelated state を混ぜず、正しい preflight へ戻る |
| stage/source snapshot mutation、malformed input | `failed` / `retained` | existing archive と source を上書き・削除しない |
| same destination with different digest | `collision` / `retained` | new snapshot identity または owner repair |
| non-fast-forward | `retryable` | bounded fetch/rebase/compare。force push はしない |
| commit/tree/index/cursor/projection/remote readback mismatch (`tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs`) | `retained` | receipt と source を保持し、exact identity を再検証 |
| legacy branch not inventoried/mapped or external authority missing | `blocked` | #4 inventory/policy を参照し、migration/deletion を実行しない |
| `--delete-source` outside legacy import or before readback | `blocked` | authority boundary violation。source は保持 |
| implementation target/validation route packet digest drift ([agents/internal-routines/design-implementation-correspondence.md](../../agents/internal-routines/design-implementation-correspondence.md)) | `blocked` | design routine で packet を再生成・再レビュー |

## Validation / Readback

Use the [operator/archive contract](../runtime/runtime-log-archive.md) for `repo-key`, `status --porcelain`, `check-clean --porcelain`, and `ensure → sync --no-push → push → check-clean --porcelain`. Local sync is not remote verification. Require branch/ref/tree/index/cursor/projection readback and retained-source check. Legacy deletion additionally binds manifest/mapping/digest and commit/tree proof before any removal.

## Exact Implementation Links

See the integrated [clause and implementation map](#design-to-implementation-trace); executable evidence belongs to [native lifecycle tests](../../tools/runtime/dispatch/agent-canon/tests/runtime_log_archive_native.rs).

## Exact #4 / #461 Owner Split

[#4](https://github.com/iwashita-nozomu/agent-canon-log/pull/4) owns external policy and exact legacy inventory; #461 owns the AgentCanon consumer adapter. See [ownership](#responsibility--owner-boundaries) and RL-009..012.

## Design-To-Implementation Trace

| Clauses | Owning implementation and readback |
| --- | --- |
| RL-001..003 | [Identity](../../tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs), [roots](../../tools/runtime/dispatch/agent-canon/src/agent_canon_source_root.rs), [paths](../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs), archive `build_context`: normalized remote/override/fallback, root/branch bindings |
| RL-004..008 | [Archive](../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs): preflight, `prepare_archive_transaction`, `stage_archive_paths`, `snapshot_hook_spool_events`, report digest, publication lock, bounded rebase/push/remote readback and `finalize_hook_spool_readback` |
| RL-009..012 | External #4 inventory, [`log_policy.rs`](../../tools/runtime/dispatch/agent-canon/src/log_policy.rs), `LegacyImportPlan`, `_finalize_legacy_import` and [migration](../runtime/runtime-log-archive-migration.md): inventory, authorized preservation/deletion and ref/tree/blob readback |
| RL-013..015 | Archive CLI sync/push/check-clean, identity validation and legacy import/finalization under [DIC](../../agents/internal-routines/design-implementation-correspondence.md): ordered target/validation digest and authority/non-regression review |

Every changed public command, path, identity/remote, generation/ref, snapshot, lock/retry, disposition, retention/deletion or readback field maps back to the affected RL clause/evidence. A plan or link alone is not an implemented/tested result.

## Clause IDs

RL-001..015 are the lifecycle clauses. Implementation differences do not weaken the policy owner split, identity/override validation, legacy preservation/deletion, immutability or exact publication order.
