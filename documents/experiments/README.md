<!--
@dependency-start
contract reference
responsibility 実験計画、ExperimentRunner、結果保持の文書入口。
upstream design ../README.md documents 索引と正本境界。
downstream implementation ../../tools/README.md 実験 tool 群の canonical owner。
@dependency-end
-->

# 実験運用

実験の生結果はここに混ぜず、[保持規約](result-log-retention-and-visualization.md)に従います。

## 構成

| 目的 | 正本 |
| --- | --- |
| Topic と記録 | [識別・実行入口](experiment-registry.md)、[scaffold・配置](../design/experiment-topic-template.md) |
| 実行 | [ExperimentRunner の設計](../design/experiment_runner.md) |
| 結果 | [批判的レビュー](experiment-critical-review.md)、[報告](experiment-report-style.md)、[保持規約](result-log-retention-and-visualization.md) |
