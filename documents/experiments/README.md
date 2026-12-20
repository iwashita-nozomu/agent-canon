<!--
@dependency-start
contract reference
responsibility 実験計画、GPU admission、ExperimentRunner、結果保持の文書入口。
upstream design ../README.md documents 索引と正本境界。
downstream implementation ../../tools/README.md 実験 tool 群の canonical owner。
@dependency-end
-->

# 実験運用

## 構成

| 目的 | 正本 |
| --- | --- |
| Topic と記録 | [registry](experiment-registry.md)、[scaffold・配置](../design/experiment-topic-template.md) |
| 実行 | [lifecycle](experiment-runner-ff97-lifecycle.md)、[runner 設計](../design/experiment_runner.md)、[GPU admission](gpu-admission-r5-source-packet.md) と `gpu-admission-r5-ordered-integration-interface.json` |
| 結果 | [批判的レビュー](experiment-critical-review.md)、[報告](experiment-report-style.md)、[保持規約](result-log-retention-and-visualization.md) |

実行証拠は experiment/report の持ち場に置き、ここの設計文書に混ぜません。
