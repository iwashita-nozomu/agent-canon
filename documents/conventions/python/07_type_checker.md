<!--
@dependency-start
contract policy
responsibility Documents 型チェッカの活用 for this repository.
@dependency-end
-->

# 型チェッカの活用

この章は、BasedPyright CLI による型検査の運用方針を定めます。

## 規約

`pyproject.toml` の `[tool.pyright]` が正本で、`pyrightconfig.json` を置くなら `extends = "./pyproject.toml"` だけ。repo root の BasedPyright で checked-in `python/` と `tests/` の baseline を保ち、test 変更も通常 baseline の後に必要な追加 path を指定します。VSCode は .vscode/settings.json の `python.defaultInterpreterPath` と実 interpreter を揃えます。未解消エラーは task/review/note に明示します。

cast や無視に頼らず、共有 `protocols.py` / `typing.py` / typed dataclass で境界を揃えます。契約 family の改名は共有層・特殊化・参照を同じ変更で直し、互換 alias は置きません。一つの BasedPyright route に `reportExplicitAny` を含めます。

## 禁止事項

明示 `typing.Any` と、設計または型注釈で解消できる `pyright: ignore` / `# type: ignore` を使いません。

## 実行例

`basedpyright --project tools/validation/code/config/basedpyright-explicit-any.json python tests`（対象だけの追加確認は `tests/<path>` / `python/<path>`）。

### 例外（最小限の ignore）

JAX や動的な外部 API はまず入口で型を正規化。それでも checker が扱えない場合だけ、直前に理由を説明して一行の `pyright: ignore` を置きます。
