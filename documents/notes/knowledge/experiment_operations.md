# Experiment Operations
<!--
@dependency-start
contract reference
responsibility Documents Experiment Operations for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


## 保存

長時間 run は逐次保存し、parent が timeout・signal・completion 欠落を診断できるようにします。

## ケース順

途中で止まっても比較に必要な条件が残るようケース順を決めます。

## `main` への持ち帰り

[保存規約](../../experiments/result-log-retention-and-visualization.md#retention-rules) に従い、raw は外部、`main` は最小 final JSON と note。source/archive を追えるようにし、発表用図は必要なら `documents/notes/assets/` へ。共通 runner と topic 固有コードは分けます。

## worktree の後始末

削除前に用途、結果、知見、次案を [worktree notes](../worktrees/README.md) へ。古い note は必要に応じて追記します。

## 監視

`nvidia-smi`、`ps` / `pgrep`、JSONL 行数、`failure_kind`、メモリ、停止後の child を確認。

## よくある失敗

partial run を正式結果にする、再集計に必要な summary を失う、比較不能な順序、残留 worker、topic に lifecycle を抱え込む。

## 運用チェックリスト

関連テストと文書をコード変更と合わせ、長時間 run 再開前には child の残留を確認。

## 関連

- [Benchmark vs Experiment](./benchmark_vs_experiment.md)
- [documents/conventions/coding-conventions-experiments.md](../../conventions/coding-conventions-experiments.md) in standalone AgentCanon;
  `vendor/agent-canon/documents/conventions/coding-conventions-experiments.md` in
  template roots
