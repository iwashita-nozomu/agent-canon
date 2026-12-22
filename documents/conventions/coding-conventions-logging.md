<!--
@dependency-start
contract policy
responsibility Documents ログ/デバッグ出力の規約（共通） for this repository.
downstream design ../experiments/result-log-retention-and-visualization.md defines retention and visualization
@dependency-end
-->

# ログ/デバッグ出力の規約（共通）

この文書は、数値計算およびテストのログ出力を対象にします。

## 1. 対象と目的

数値計算・テスト・HLO の比較と再現のために形式を揃えます。保持・配置・可視化は [ログ保持](../experiments/result-log-retention-and-visualization.md) が正本です。

## 2. 基本方針

標準出力の 1 行を 1 JSON record（JSONL、バイナリ不可）とし、必要時に転送します。保存先は run ごとに分けます。

## 3. JSON キー規約

キーは `source_file`、`func`、数値の `iter` と、`res_norm` 等の種類を示す snake_case を使います。

### 3.1 HLO 解析ログ

既定では無効で、明示フラグ時だけ JSONL を出します。推奨キーは `case="hlo"`、`tag`、`dialect="stablehlo"|"hlo"`、`hlo`。

## 4. 保存方針

通常は stdout を既存実行結果で確認し、根拠だけ保持します。`tests/logs/` は ignore 対象で `pytest.raw.txt`、`pytest.jsonl`、`exit_code.txt` を分離。実験/benchmark の raw は `experiments/<topic>/result/<run-id>/`、報告は `experiments/<topic>/report/<run-id>.md`。ユーザー向け主張には raw だけでなく `summary.json`、Markdown report または compact JSONL を残します。

## 5. ディレクトリ名規約（ログ）

`tests/logs/[YYYYMMDD]-[HHMMSS]`。角括弧を含めます。

## 6. 禁止事項

JSONL に非 JSON や一行複数レコードを混ぜません。

## 7. JAX 向けの注意

- JAX では `jax.debug.print` を使い、`DEBUG` ガードで制御します。

## 8. 検証

消費側の record/owner/writer 契約で検証し、関数名だけで writer の責務を決めません。関連ツール: `tools/bin/agent-canon jsonl-to-md <input.jsonl> <output.md>`、`tools/bin/agent-canon summarize-hlo-jsonl <hlo.jsonl> > summary.json`、`dot -V`。
