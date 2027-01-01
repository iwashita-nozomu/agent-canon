<!--
@dependency-start
contract policy
responsibility Documents ログ/デバッグ出力の規約（共通） for this repository.
downstream design ../experiments/result-log-retention-and-visualization.md defines retention and visualization
@dependency-end
-->

# 数値計算とテストのログ

JSONL は標準出力の一行に一レコードとし、`source_file`、`func`、`iter` や `res_norm` など、
観測量が分かる名前を使います。JAX のデバッグ出力には `jax.debug.print` が使えます。
HLO の記録を選んだ場合は `dialect` で StableHLO と HLO を区別します。

テストの出力は実行別の `tests/logs/[YYYYMMDD]-[HHMMSS]/` に置きます。
実験の出力と報告は[結果の保管規約](../experiments/result-log-retention-and-visualization.md)に従います。
