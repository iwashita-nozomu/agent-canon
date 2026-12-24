# 依存順に揃えるコード移行

<!--
@dependency-start
contract workflow
responsibility Connects bounded coverage traversal, incremental repair, evidence invalidation, and dependency-complete commit boundaries without a second workflow engine.
downstream design ../skills/code-cleanup.md consumes the shared asset universe and streaming semantic cleanup
upstream design ../skills/dependency-analysis.md owns dependency discovery and the Change Impact Packet
upstream design ../skills/refactor-loop.md owns behavior-preserving repair batches and selected validation
upstream design ../../documents/operations/BRANCH_SCOPE.md owns dependency-complete commit planning and exact-tree validation
upstream design ../skills/change-review.md owns independent review and focused rechecks
upstream design ../COMMUNICATION_PROTOCOL.md owns bounded handoff and context reuse
upstream design ../skills/tokens.md owns measured token-efficiency claims
upstream design github-status-lifecycle.md owns Issue and PR status readback
downstream design README.md indexes this internal workflow
@dependency-end
-->

## 選択と責務

対象をまたぐ修正・置換では、既存の `dependency-analysis`、`refactor-loop`、
`change-review` を使います。実行順は
[CODEX_IMPLEMENTATION](../canonical/CODEX_IMPLEMENTATION.md#5-implementation) に従います。

## 対象と修正方針

依頼・差分・契約から対象と移行単位を決め、API、必要な利用側、設定、生成元、テスト、文書をまとめて確認します。既存機能で足りない責務だけを所有側で補い、未解決の前提は編集前に調べます。変更順は会話で共有し、別台帳や全体再調査は追加しません。

## 実装と旧コードの整理

同じ契約を変える利用側・設定は一緒に移します。予定した差分が揃ったら、旧コード・専用補助・ラッパー・重複設定・生成物・参照を退役させます。[統合](../skills/integration.md)で意図した削除を復活させません。

## 最終検証と公開

整理後の最終状態を整形し、変更契約に必要な検証をまとめます。途中の行・helper・ファイル・commitごとの検査は要求せず、有効な証拠を再利用します。検証済み source と実際の結果だけを報告し、[ブランチ規約](../../documents/operations/BRANCH_SCOPE.md)に従います。

## 引継ぎ

未完の目的、契約、方針、残る操作を会話または native handoff に残します。既存のソース・差分・結果を再利用し、トークンや実行量の改善は実測に基づきます。
