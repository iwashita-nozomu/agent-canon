# Experiment Directory Planning
<!--
@dependency-start
contract reference
responsibility Documents Experiment Directory Planning for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


実験コードの配置は、再現に必要な入口を 1 か所で辿れるかを基準に決めます。

## 先に結論

共通 runner は runtime 層、topic 固有処理は `experiments/<topic>/`。raw を置く場所は [保存規約](../../experiments/result-log-retention-and-visualization.md#retention-rules) が正本です。

## なぜ実験共通部を topic から分けるか

共通モジュールに topic を混ぜず、各実験の再現入口を一か所で読めるようにします。

## 標準配置

現在の file 配置と run ID は [registry](../../experiments/experiment-registry.md) を参照。旧 notebook の例は現行の必須構成ではありません。

## 運用上の分離

短い確認・コード変更と、隔離した長時間実行・保存を区別します。benchmark と実験の成果物も分けます。

## Surviving Lessons

topic 側に再現入口を寄せ、共通 lifecycle は runner へ。保存 branch とコード branch を分けると衝突を減らせます。

## References

- [benchmark_vs_experiment.md](./benchmark_vs_experiment.md)
- [documents/conventions/python/30_experiment_directory_structure.md](../../conventions/python/30_experiment_directory_structure.md) in standalone
  AgentCanon; `vendor/agent-canon/documents/conventions/python/30_experiment_directory_structure.md`
  in template roots
