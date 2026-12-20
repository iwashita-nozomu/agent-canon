# Engineering Avoidances
<!--
@dependency-start
contract policy
responsibility Documents Engineering Avoidances for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


この note は、repo-wide に何度も読み返す avoid list を短く固定します。

## この文書の読み方

横断的な失敗例の索引。正本 policy や承認済み design の代わりにしません。

## Avoid

- **根拠なしの実装:** 会話や古いログ・別 worktree の scope を今回の要求に置き換えない。
  Approved design、実装 packet、trace、test plan と既存資料・コードを確認。衝突を
  fallback、wrapper、分岐、test 緩和で隠さず担当へ返す。調べて解ける曖昧さは先に調べる。
- **二重化・越権:** 既存ライブラリ・責務・実入口を見ずに helper、DSL、互換経路を増やさない。
  旧 caller の移行を先送りしない。設計や局所 precedent にない API・設定・識別子、範囲外の
  fusion や runner 変更を追加しない。欠落 path は parent/source/runtime root を確認して判断。
- **公開先・完了の誤認:** Git の branch・実 remote を確認せず push しない。途中 slice、
  未反映の review、未検証の実装を完了扱いしない。正本と runtime 入口を揃え、必要な
  review、検証、認可済み公開を終える。
- **役割の混同:** Spark を要件、詳細設計、重要レビュー、最終判断に使わない。plan/design/flow
  review の instance を兼務させず、学術文の記号・論理 review を著者判断だけで閉じない。
- **環境の増殖:** Host-global install や ad hoc venv を repo の正本にしない。agent/CI/検証・
  実験 helper を root `scripts/` に集めず、外部 runner と bridge の spawn を重複させない。
- **比較の誤り:** partial/spot/debug/smoke は正式比較ではない。correctness と性能、
  環境ノイズと失敗型、成功・失敗・worst case を分ける。難度を飛び飛びに測って frontier を
  断定せず、failure-onset dimension を記録。baseline なし、玩具入力、dense Jacobian で
  trainer 代替・性能優越・スケーラビリティ・一般定理を主張しない。
- **実験境界の破壊:** コード・protocol・runtime flag を混ぜて効果を測らない。runner、
  scheduler、GPU slot/env、cleanup、monitoring を topic で再実装せず CPU fallback にも
  しない。ad hoc path、rename、resume を足さず、raw だけで note/report を省略しない。
- **異なる数値経路の混同:** 任意 JAX callable を native で直接動くと見なさない。
  generic、specialized coefficient、export generic を分け、specialized evidence で
  generic 要求を閉じない。Process 間は serializable manifest と reconstruction recipe。
  `LoadedProgram` は runtime lifetime であり compile DAG node ではない。
- **根拠のない探索と配置:** 一般 weighted case に合わない unrestricted permutation-group
  enumeration は継続しない。一時メモは `documents/notes/`、正本と分ける。

## Source

- 2026-04-10 に `/mnt/git/agent-canon.git`、`/mnt/git/experiment_runner.git`、`/mnt/git/jax_util.git`、`/mnt/git/server_develop.git`、`/mnt/git/template.git` と対応する `/mnt/l/workspace/*` の `documents/`、`documents/notes/`、worktree logs を検索して抽出しました。

## When To Re-Read

新規 worktree、Docker/CI/依存更新、実験 closeout、横断 workflow の整理前。
