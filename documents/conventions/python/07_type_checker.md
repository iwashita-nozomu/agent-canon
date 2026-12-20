<!--
@dependency-start
contract policy
responsibility Documents 型チェッカの活用 for this repository.
@dependency-end
-->

# 型チェッカの活用

この章は、BasedPyright CLI による型検査の運用方針を定めます。

## 要約

型安全は cast や抑制より BasedPyright と共有型境界で担保します。

## 規約

- 正本は `pyproject.toml` の `[tool.pyright]`。root の `pyrightconfig.json` は
  `extends = "./pyproject.toml"` の薄い互換用です。
- repo root で設定済みの通常 baseline（`python/` と `tests/` の存在する範囲）を通し、
  必要時だけ対象を追加確認します。VSCode/Pylance は `.vscode/settings.json` の
  `python.defaultInterpreterPath` を基準に、`Python: Select Interpreter` で合わせます。
- `reportExplicitAny` と型検査に同じ実行経路を使い、未解消は task・review・note に記録します。
- 型境界は package root 付近の `protocols.py`、`typing.py`、typed dataclass。契約 family は
  利用側と一緒に改名し、互換 alias を併存させません。

## 禁止事項

明示的な `typing.Any` と、型設計で解消できる `pyright: ignore`・`# type: ignore` は禁止します。
型チェックの代わりに `cast` を使うことも避けます。

## 実行例

- baseline 全体: `basedpyright --project tools/validation/code/config/basedpyright-explicit-any.json python tests`
- テストを触ったとき: `basedpyright --project tools/validation/code/config/basedpyright-explicit-any.json tests/<subdir-or-file>`
- 特定モジュールだけを確認したいとき: `basedpyright --project tools/validation/code/config/basedpyright-explicit-any.json python/<subdir-or-file>`

### 例外（最小限の ignore）

- JAX の制御フローや dynamic な third-party API を含む式は、型チェッカが追従できず **実装上どうしても** `ignore` が必要になる場合があります。
- その場合は、次の条件をすべて満たす範囲で **最小限**に許可します。
  - まず boundary で型を正規化し、`ignore` を不要にできないか試す。
  - それでも解消できない場合のみ、`pyright: ignore` を 1 行単位で付ける。
  - `ignore` の直前に「なぜ解消できないか」を **丁寧にコメント**で説明する。
