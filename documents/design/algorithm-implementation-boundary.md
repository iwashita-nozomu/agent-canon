<!--
@dependency-start
contract policy
responsibility Documents アルゴリズム数理・実装境界方針 for this repository.
upstream design ./README.md durable document index
upstream design ../conventions/REVIEW_PROCESS.md review gate for equation/spec alignment
upstream design ../experiments/experiment-critical-review.md mathematical validity review
upstream design ../../agents/skills/research-workflow.md research workflow equation-to-code mapping
upstream design ../conventions/coding-conventions-python.md Python implementation policy entrypoint
upstream design ../conventions/coding-conventions-cpp.md C++ implementation policy entrypoint
upstream implementation ../../bootstrap.sh standalone runtime entrypoint
@dependency-end
-->

# アルゴリズム数理・実装境界方針

数式や仕様から必要な性質を導き、その性質を入力から利用側まで保つ構成を選びます。設計の出発点は目的・制約・有効な入力です。現在の式の書き方、モジュールの境界、実験の指標は、目的を実現するために選んだ手段です。

## 基本原則

問題を見つけたら、仮定から必要な性質が導けるか、導いた性質が実装と評価で保たれているかをたどります。例えば確率の総和がずれるときは、定義と正規化の対象を確かめます。定義どおりの集計で総和が保証されるなら、その集計を一か所で行い、出力ごとの再補正を除きます。

## Boundary Map

[手法の根拠](../../agents/skills/computational-optimization.md#method-choice)から、必要な入力・変換・状態・出力を既存の API と対応付けます。関係する単位、形状、精度、定義域、乱数、更新順、停止条件や失敗時の扱いを利用側まで確認します。状態の所有者と寿命を明確にし、入出力や実行環境の処理は計算から分けます。

式の同値変形は成立条件を、近似や安定化は解・勾配・誤差への影響を示します。複数の演算が同じ性質を支える場合は、組み合わせた結果で判断します。

## テストとレビュー

[元の要求](../../agents/canonical/CODEX_IMPLEMENTATION.md#design-integrity-gate)に対し、導出、既知解、独立した参照、既存の試験から必要な根拠を選びます。境界値や丸め誤差が保証を左右する場合は、その条件で確かめます。実行時間や資源の測定は性能の根拠に使います。

## Closeout 条件

新しい根拠で解法を変えたときは、旧方針に依存する処理、設定、試験の前提、実験結果と説明をたどります。必要な保証と独立した期待値を保ち、[役目を終えた部分](../../agents/skills/refactor-loop.md#移行と確認)を整理します。
