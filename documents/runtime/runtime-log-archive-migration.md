<!--
@dependency-start
contract reference
responsibility Records historical archive migration and current retention boundary.
upstream design runtime-log-archive.md runtime log archive ownership and branch policy
@dependency-end
-->

# 旧ランタイムログの保持

2026-05-25、旧 source-tree の hook JSONL と eval Markdown を外部アーカイブの `legacy-import/` 以下へ移行した。旧 branch 42件については同じ外部 policy repository が read-only inventory を記録したが、自動移行・削除を許可するものではない。

AgentCanon の運用では過去 inventory の再取得、旧 source-tree の移行、削除を行わない。既存ログと保存証跡をそのまま保持する。将来別途移行する場合は対象、元 head、移行先を明示して承認を得る。転送した内容の digest と remote の readback を確認できるまで元を残す。

通常の所有・同期ルールは [runtime-log-archive.md](runtime-log-archive.md) に従う。
