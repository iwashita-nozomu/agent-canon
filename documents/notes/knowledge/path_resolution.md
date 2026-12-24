# Path Resolution
<!--
@dependency-start
contract reference
responsibility Documents Path Resolution for this repository.
upstream design README.md notes lifecycle index
@dependency-end
-->


## Markdown の画像パス

画像は文書からの相対パスを使い、永続化する図は `documents/notes/assets/` へ。

## Markdown のリンク

`main` の note は永続ファイルを指し、一時 worktree の参照や本文の核心はリンクだけに預けません。

## Python 実行パス

import root は `/workspace/python`。script の `sys.path` を書き換えず、runner から子へ `PYTHONPATH` を明示します。

## 実験結果の保存先

raw は別保管し、`main` には必要な集計と note のみ。
[保存契約](../../experiments/result-log-retention-and-visualization.md) を参照。

## よくある失敗

絶対画像パス・一時 worktree 参照・子への `PYTHONPATH` 渡し忘れ。
