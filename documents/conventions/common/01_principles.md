<!--
@dependency-start
contract policy
responsibility Documents 基本方針 for this repository.
@dependency-end
-->

# 基本方針

この章は、実装全体で優先する判断基準をまとめます。

## マジックナンバー

由来不明の裸の数値は使いません。調整値は公開引数か typed config、局所値は用途が分かる名前付き定数、dtype 依存値は公開引数か `jnp.asarray(..., dtype=...)` で型に合わせます。自明な例外は下記の許容値に限ります。

## 数値ハードコード検証

Python / C++ の実装変更では、裸の数値リテラルを機械的に検査します。
既定では `-1`、`-0.5`、`0`、`0.5`、`1`、`2` と対応する小数表記だけを自明な値として許容します。
それ以外の値は、名前付き定数、typed configuration、公開 API 引数、または明示的な行コメント許可へ移します。

```bash
ruff check \
  --config tools/validation/code/config/ruff-magic-values.toml \
  --select PLR2004 python
```

意図的な Python の式や標準由来の定数は、Ruff の行末抑制 `# noqa: PLR2004` を使い、
C++ では clang-tidy の `// NOLINT(readability-magic-numbers)` を使って、なぜ名前付き定数にしないかを局所的に説明します。
許可コメントは「後で直す」逃げ道ではなく、数式・標準・プロトコル上その場に置く方が読みやすい場合だけ使います。

CI では選択した Python source path（production と tests を含む）に対して Ruff の同じ設定を走らせます。
テスト内でも tuning parameter、反復回数、閾値、shape などを複数箇所で使う場合は名前付き定数にします。

## 規約

読みやすさと保守性を第一にし、複雑な分岐と不要な依存を増やさず、追加は目的が明確なものだけにします。
