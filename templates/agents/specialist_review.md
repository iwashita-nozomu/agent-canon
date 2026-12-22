# 専門レビューの共通様式

<!--
@dependency-start
contract template
responsibility Provides one shared finding and evidence form for six specialist review outputs.
upstream design ../../agents/canonical/ARTIFACT_PLACEMENT.md artifact placement contract
upstream reference ./_partials/reader_map.md reader guidance
upstream reference ./_partials/review_contract.md review evidence boundaries
upstream reference ./_partials/findings_required_change_table.md findings and disposition
@dependency-end
-->

担当レビューに必要な欄だけ使い、出力名は既存の担当設定に従います。

- Run ID:
- Task:
- Owner:

[読者マップ](_partials/reader_map.md)・[レビュー契約](_partials/review_contract.md)・[指摘表](_partials/findings_required_change_table.md)を参照します。

| レビュー | 確認点 |
| --- | --- |
| 成果物（`artifact_review.md`） | code と script の完全性、raw result の保存、environment bundle の品質、rerun package の準備状況 |
| ベンチマーク（`benchmark_review.md`） | 比較条件の公平性、confounder と隠れた非対称性、case mix と coverage、benchmark の anti-pattern と過大主張リスク |
| データ再利用（`fair_data_review.md`） | metadata の完全性、naming と path の明確さ、元の session 外での再利用性、durable result の整理 |
| 機械学習（`ml_science_review.md`） | 仮定と scope limit、制約と不確実性、読者向け報告の品質、過大主張と根拠のない解釈 |
| 再現性（`reproducibility_review.md`） | provenance と commit traceability、exact command と seed、environment capture、別の読者による rerun 可能性 |
| 科学計算（`scientific_computing_review.md`） | incremental change の規律、testability と automation、prototype と production の境界、ad hoc な手作業の回避 |
