<!--
@dependency-start
contract policy
responsibility Documents 命名規約（Python） for this repository.
@dependency-end
-->

# 命名規約（Python）

対象: `python/` 配下の checked-in package と module。

## この文書の読み方

公開 API の設計は対応する実装規約を参照します。ここでは識別子だけを扱います。

## 要約

ファイル・関数は snake_case、クラス・Protocol は PascalCase。公開と内部を区別します。

## ファイル名

module が所有する概念を `snake_case.py` で表します。略語は一般的なものに限り、
`new_*`、`tmp_*`、`*_wrapper`、`*_bridge`、`*_misc`、`*_helpers` など
一時都合で命名せず、既存 module へ統合するか変換元・先を明示します。

### 禁止/注意

大文字・空白・ハイフン混在を避けます。

## 関数名

操作と対象を動詞で示します。たとえば `parse_*`、`collect_*`、`check_*`、`write_*`。
`do_*` 等の総称だけは避け、変換は `source_to_target`、判定は `is_*`、`has_*`、
`check_*` から返り値が読めるものを選びます。証明や IR も workflow の都合ではなく
runtime の公開境界・projection・成果物の責務で命名します。

## クラス名・Protocol名

PascalCase で先頭に概念、末尾に役割を置き、`Mgr` 等の不明瞭な略形を避けます。

## 契約 family の命名

基底名を一つ選び、特殊化でも保存します。制約は prefix/suffix の一方に統一し、
改名時は互換 alias を増やさず利用側も同じ差分で更新します。

### 公開API と内部関数

公開対象は `__all__` に列挙し、内部名は `_` から始めます。

### テスト用補助

テスト名は `test_*`、直接実行の内部補助は `_run_*` を推奨します。

## 例

`run_experiment`（公開）・`_run_registered_command`（内部）、
`OptimizationProblem` → `VectorOptimizationProblem`（特殊化）。
