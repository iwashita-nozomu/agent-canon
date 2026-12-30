# Notes Hub
<!--
@dependency-start
contract reference
responsibility Documents Notes Hub for this repository.
upstream design ../../README.md repository entrypoint and operating context
upstream design ../README.md document index and notes placement boundary
@dependency-end
-->


`documents/notes/` は、長く残したい知見、比較、要約、補助メモを置く場所です。
規約や設計の一次情報は `documents/` に残し、ここではそれに昇格させる前の知見や、run をまたいで残したい判断を扱います。

## この文書の読み方

カテゴリで置き場を選びます。正本の規約・設計は `documents/` に残します。

## カテゴリ

| 置き場 | 内容 |
| --- | --- |
| [experiments](experiments/README.md) | 実験間の比較・要約 |
| [themes](themes/README.md) | 話題別の調査・実験の知見 |
| [knowledge](knowledge/README.md) | 繰り返し使う知識 |
| [branches](branches/README.md)、[worktrees](worktrees/README.md) | 例外運用の記録 |
| [guardrails](guardrails/README.md)、[failures](failures/README.md) | 回避策、再発防止 |

Branch/worktree の記録は [例外運用](../operations/worktree-lifecycle.md) に限ります。

必要な知見は既存の正本に統合します。作業経過・途中試行・個々の検証について新しい note を作りません。既存文書で足りるものは削除し、長期に独立して参照する価値がある場合だけ note を残します。

記録の選択・再利用・昇格は [notes lifecycle](../operations/notes-lifecycle.md) に従います。
