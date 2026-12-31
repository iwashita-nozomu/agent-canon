<!--
@dependency-start
contract design
responsibility Defines runtime-log identity, publication, and retention boundaries.
upstream design ../runtime/runtime-log-archive.md reader-facing runtime-log contract
upstream design ../runtime/runtime-log-archive-migration.md historical migration boundary
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs resolves source identity
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_archive_paths.rs resolves logical archive paths
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/runtime_log_archive.rs publishes and verifies archive data
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/runtime_log_archive_native.rs exercises archive behavior
@dependency-end
-->

# Runtime Log Repository Lifecycle

この設計は[利用者向け archive 契約](../runtime/runtime-log-archive.md)を支える保証を定めます。
Log repository が archive layout、branch、retention、legacy data policy を所有します。
AgentCanon は source identity と path を解決し、選択された evidence を stage して既存 archive owner 経由で公開します。

## Reader Map

Command と producer route は runtime archive contract に従います。この文書は各 route が守る
identity、transaction、concurrency、retention の境界を定めます。

## Responsibility / Owner Boundaries

Archive policy と履歴データの authority は log repository です。AgentCanon は consumer であり、
CLI が branch policy を作ったり、旧 record を移行・削除したり、remote publication result の代わりに
local state を使ったりしません。

## Exact Data / State Model

### Stable identity, root, and branch

Publication identity は正規化した network remote から決まります。明示的な
`AGENT_CANON_SOURCE_REPOSITORY_ID` は remote と一致する場合だけ受理します。Path、branch 名、chat text は
repository identity の根拠にしません。Archive path は durable logical locator として保存し、実行時に
選択した runtime root と external archive root の下で解決します。Archive owner が source の
`logs/<repository-id>` branch を選びます。

### External operator preflight and internal sync transaction

`ensure`、`status`、`check-clean` は archive state を準備または観測します。これらは公開しません。
`sync` は選択された input を stage し、byte snapshot を作り、commit 後に remote と比較します。
Force push をせずに push し、結果を読み戻します。準備と公開の evidence は分けます。

### Snapshot and concurrency

Snapshot は immutable な content-addressed data です。同じ内容の再送は idempotent です。使用済み destination
に異なる内容を置く場合は collision とします。Concurrent writer は lock と bounded compare/rebase を使います。
Source mutation、foreign dirty state、conflict、collision、readback failure があれば pending source data と
既存 archive を保持します。

### Legacy and retention

Archive consumer は既存の legacy data を保持します。Migration と deletion は log repository の明示的な
policy authority が必要で、通常の sync には含めません。[移行記録](../runtime/runtime-log-archive-migration.md)
は過去の source-tree import を記録します。

## Invariants

- Identity または remote evidence がないか衝突する場合、公開を止めます。
- Local commit だけでは配達を証明しません。成功には remote readback が必要です。
- 公開が失敗または未確定なら、retry 用の source input を保持します。
- 通常 sync は既存 archive record を書き換えたり削除したりしません。

## Side Effects

Preflight は checkout を準備する場合があります。公開では append-only archive state を stage・commit し、
push 後に remote result を確認します。これらの effect は明示選択した archive repository と runtime spool
の範囲に限ります。

## Failure Semantics

Identity の不正、信頼できない checkout state、source bytes の変化、destination collision、concurrent update、
remote readback failure は archive CLI の結果に従って公開を停止または保留します。入力 owner の問題を解決するか、
同じ公開を retry します。無関係な state を上書きしたり force-push したりしません。

## Validation / Readback

既存の `runtime-log-archive-git` command は
[archive contract](../runtime/runtime-log-archive.md#publication-sequence) に従います。
Remote ref と公開内容の readback が配達 evidence です。

## Exact Implementation Links

Native owner は `log_repository_identity.rs`、`eval_archive_paths.rs`、`runtime_log_archive.rs` です。
実装の詳細と test はそれぞれの source と共に管理します。この設計は behavior の境界を示し、symbol inventory
にはしません。

## Exact #4 / #461 Owner Split

Archive policy は log repository の policy owner が管理します。AgentCanon consumer adapter はここに記した
source-qualified publication を実装します。別の[移行記録](../runtime/runtime-log-archive-migration.md)は
read-only history として残します。
