# Experiment Result JSON Archive
<!--
@dependency-start
contract reference
responsibility Documents Experiment Result JSON Archive for this repository.
upstream design ../README.md notes lifecycle index
@dependency-end
-->


再集計に必要な完走 run の final JSON だけを `main` に残し、raw JSONL・部分結果・
巨大ログは別保管します。note には branch、元の保管場所・データ、残した理由を記載します。
数理的誤りが判明した結果や、削除する実験コードに対応する結果は
[削除・保存規約](../../../experiments/result-log-retention-and-visualization.md#withdraw-experiment-code-and-results)
に従って取り除きます。
