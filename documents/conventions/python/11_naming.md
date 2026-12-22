<!--
@dependency-start
contract policy
responsibility Documents 命名規約（Python） for this repository.
@dependency-end
-->

# 命名規約（Python）

対象: `python/` 配下の checked-in package と module。

## ファイル名

module の責務を表す `snake_case.py`。大文字・空白・ハイフンの混在や意味の薄い略語、`new_*`、`tmp_*`、`*_util`、`*_misc`、`*_helpers` を避けます。wrapper/bridge が domain の概念でなければ既存 module に統合し、独立責務なら何から何へ変換するか命名します。

## 関数名

実際の目的が読む側に分かる `snake_case` の動詞。loader/parser、collector、validator、writer は `load/parse`、`collect/list`、`check/validate`、`write/persist` を候補にします。`do/handle/process/manage` は対象と成果を伴う場合のみ。変換は `source_to_target` / `build_<target>_from_<source>`、判定は `is/has/check` で bool と finding/report を区別します。証明・IR・生成コードも一時 workflow でなく runtime root/projection/artifact の責務で命名します。

## クラス名・Protocol名

class / Protocol は `PascalCase`、役割語を末尾にして型空間・責務を前に示します。意味の薄い短縮名は避けます。

## 契約 family の命名

共有基底名を特殊化でも保持します（`TaskContext` → `RemoteTaskContext`）。制約を表す prefix/suffix は同じ repo 内で統一し、互換 alias で新旧名を併存させず caller も更新します。

### 公開API と内部関数

公開は `__all__` と先頭 `_` なし、内部は先頭 `_`（例: `run_experiment` / `_run_registered_command`）。

### テスト用補助

test は `test_*`、既存の直接実行補助が必要なら外部用ではない `_run_*`。
