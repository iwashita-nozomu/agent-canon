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

- 実装時は標準出力で出力します。通常の結果は既存の実行結果を使い、保持が必要な根拠だけ保存します。
- 保持するテストログは `tests/logs/` の無視対象に置き、従来の `pytest.raw.txt`（生ログ）、`pytest.jsonl`（JSONL）、`exit_code.txt`（終了コード）を区別します。保存経路は [ログ保持の正本](../experiments/result-log-retention-and-visualization.md) に従います。
- 実験や benchmark の raw result は `experiments/<topic>/result/<run-id>/` に置き、
  human-readable report は `experiments/<topic>/report/<run-id>.md` に置きます。
- user-facing claim の根拠になる run は、raw log だけでなく `summary.json`、
  Markdown report、または compact JSONL summary を残します。

## 5. ディレクトリ名規約（ログ）

- 形式: `tests/logs/[YYYYMMDD]-[HHMMSS]`
- 角括弧 `[]` を **必ず**入れます。

## 6. 禁止事項

JSONL に非 JSON や一行複数レコードを混ぜません。

## 7. JAX 向けの注意

- JAX では `jax.debug.print` を使い、`DEBUG` ガードで制御します。

## 8. 検証

Log record shape, ownership, and writer/reader boundaries are checked by the
contracts that consume those records. Function names alone do not define a log
writer contract.

結果ログと可視化 helper:

```bash
tools/bin/agent-canon jsonl-to-md <input.jsonl> <output.md>
tools/bin/agent-canon summarize-hlo-jsonl <hlo.jsonl> > summary.json
dot -V
```
