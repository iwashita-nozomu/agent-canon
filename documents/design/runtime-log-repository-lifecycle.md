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

## Identity

実行元の正規化したネットワークリモートからリポジトリを識別します。
`AGENT_CANON_SOURCE_REPOSITORY_ID` を指定した場合はこの識別子と照合します。
保存先はログリポジトリが選ぶ `logs/<repository-id>` ブランチです。
論理パスは指定した実行領域と外部アーカイブの下で解決します。

## Publication

[配送](../runtime/runtime-log-archive.md#publication-sequence)は同一の記録を一度だけ保存します。
同じ保存先に内容の異なる記録があるときは競合として扱います。
書き込みはロックで直列化し、リモートの先行更新には上限付きで再試行します。

配送が完了するまで、送信元の記録と既存のアーカイブを保持します。
履歴の保管と[移行](../runtime/runtime-log-archive-migration.md)は、ログリポジトリの運用方針に従います。
