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

## 置くもの

残す判断、複数 run の比較、調査・設計メモ、最小実験要約、例外 branch/worktree の知見、
host 固有 Git mirror 手順を置きます。

## 置かないもの

別の場所が正本のルール、巨大な生成物・raw log、消える branch/worktree だけに依存する本文、
内容のないリンク集は置きません。

## Main Carry-Over Rule

- `main` に残したい要約、観測、判断のうち、規約、レビュー、実コードに属さないものは `documents/notes/` に置きます。
- worktree を削除する前に、残すべき `documents/notes/` は `main` に commit 済み、または `main` に merge 済みでなければなりません。
- `results/*` branch に raw 結果を残す場合でも、`main` から辿る要約 note は `documents/notes/` 側へ持ち帰ります。
- `main` に持ち帰る実験結果は、完走した fresh run の最小 final JSON と要約 note に限ります。
- partial run は診断材料として扱い、`documents/notes/` の canonical result にはしません。

## Growth Rule

作業中の判断・引継ぎは会話。closeout で再利用知識・topic synthesis・再発防止を再編し、
[notes lifecycle](../operations/notes-lifecycle.md) に従い適切なカテゴリに残します。
恒久的な preference は [AGENTS.md](../../AGENTS.md) または担当する正本へ。
再利用する private feedback は `agent-canon-log`、生の会話と観測は対応する証拠の置き場へ。

## 書き方

トピックを主にした Markdown。文献には出典、解釈には `Idea:`、
`Interpretation:` または `Consideration:` を付け、結論を本文に置きます。
古い note は必要な補足だけ追記し、host 固有 mirror 手順は
[mirror procedure](github-mirror-procedure.md) へ。カテゴリの template は任意です。
