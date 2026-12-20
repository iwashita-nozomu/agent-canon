<!--
@dependency-start
contract policy
responsibility Documents Python コーディング規約 for this repository.
upstream design ./DOCSTRING_GUIDE.md owns semantic Docstring clauses and sparse projection traces
downstream design ../design/algorithm-implementation-boundary.md algorithm math-to-code boundary policy for Python implementations
downstream design ./object-oriented-design.md general OOP policy for Python class decisions
@dependency-end
-->

# Python コーディング規約

この文書は、`python/` と `tests/` を前提にした Python 実装向け規約の入口です。
特定 package 名や過去 project の前提は持ち込まず、template で再利用できる共通部分だけを残します。
厳格な実装と文書の書きぶりは [documents/conventions/coding-conventions-house-style.md](coding-conventions-house-style.md) を併読してください。

## クイックスタート

対象の型・命名・責務は [目次](#目次) の正本を選び、数値リテラルは [基本方針](common/01_principles.md#数値ハードコード検証) を確認します。変更した契約を basedpyright・pytest 等で検証します。

## Docstring projection

[Docstring 正本](DOCSTRING_GUIDE.md)の意味・skeleton を triple quotes、Google/NumPy/PEP 257 互換の表現へ投影します。責務一文に必要な semantic delta だけ続け、`Args`/`Returns`/`Raises`/`Yields` は必要時のみ。静的表現にある署名、型、フィールド、名前は繰り返さず、投影・省略・owner 返却は既存 DIC trace へ戻します。

## Python public surface

`__all__`、package export、先頭 `_` による公開境界は Python 規約の owner です。公開名の
選択と wildcard import の扱いは [coding-conventions-house-style.md](./coding-conventions-house-style.md)
に従い、Docstring は公開名の一覧を複製しません。

## 現在の対象

checked-in `python/` と共有 runtime、`tests/` の pytest、運用入口の Python script が対象。framework 固有方針は必要な repo だけ選びます。

## 行長

固定 100 文字制限は設けず、可読性と project の formatter/`pyproject.toml` に従います。長い型、URL、import、header 等は機械可読性を壊して折り返しません。行長を gate にしない Ruff 設定は `E501` を ignore します。

## Import と責務境界

- 未使用 import と wildcard import は Ruff の `F401`、`F403`、`F405`、`F406` で検出します。
- `responsibility-scope.toml` は tracked path の所有権を定めます。Python module 間の依存規約は定義しません。
- module boundary の設計が変更される場合は、変更対象 package の実際の契約 owner と caller evidence を確認します。

## Library と helper-first の禁止

- code edit の前に原因調査を残します。少なくとも `Observation:`、
  `Hypothesis:` / `Root Cause:`、`Expected Fix Surface:` / `Selected Surface:`、
  `Validation Before Edit:` / `Support Evidence:` を run artifact、issue、または
  design note に書き、どの code path をなぜ触るかを明確にします。
- vendored dependency、installed package、`site-packages`、`node_modules` の
  library implementation を直接書き換えません。必要な場合は wrapper /
  adapter、fork / upstream patch、または manifest-backed vendor import として
  扱います。
- 実装の最初の一手として helper-like function を増やしません。先に owning
  class / module contract、責務 scope、issue、docs、test のいずれかで境界を
  固定し、既存 helper / API を再利用できない理由を明示します。
- 対象差分と呼び出し元を確認し、挙動を足さない pass-through wrapper や重複 helper は、
  例外処理・契約・可読性を保ったまま既存実装へ統合できるか判断します。
- helper / local function は、推測したカテゴリではなく、実際の責務を表す名前にします。

## SOLID 設計契約

OOP / SOLID の起動は [オブジェクト指向設計方針の適用条件](./object-oriented-design.md#この文書の読み方)
に従います。object contract が実質的に変わる場合だけ、Python 固有の
`tools/runtime/dispatch/agent-canon/src/oop/readability.rs` を SOLID principle signal の primary OOP evidence route にします。
class や型の存在、意味を変えない annotation 修正だけでは追加検査を起動しません。
`tools/runtime/dispatch/agent-canon/src/oop/readability.rs` の `SOLID_PRINCIPLES_BY_KIND` が finding kind から
SOLID 見出しへの機械投影を所有します。
`check-solid-evidence` は SOLID-sensitive な Python 差分と
OOP readability report の `scanned_paths` coverage を照合します。

Single responsibility、Open/closed、Liskov substitution、Interface segregation、Dependency inversion の
意味と共通実装判断は [SOLID との対応](./object-oriented-design.md#solid-との対応) を正本とします。
Python 入口に第二の意味・実装契約・signal 対応表は置きません。静的 signal は semantic proof ではなく、
正本の判断手順で caller contract と実際の evidence に照らして扱います。

上記条件で SOLID / OOP review が選択された場合だけ、pytest wrapper ではなく該当 checker command を
validation route に置きます。repo-wide の OOP review が選択された場合は `$oop-readability-check` を使い、
Markdown / JSON report の SOLID principle signal counts、OOP dimension、finding kind、`path:line` を
既存 design artifact に引用します。その closeout では
`tools/bin/agent-canon check-solid-evidence --changed --evidence <oop-readability-report>`
で選択対象の path と evidence の対応を確認します。未選択の OOP review へ追加の closeout gate を作りません。

## 目次

1. [対象](python/01_scope.md)
2. [関数の型注釈](python/04_type_annotations.md)
3. [コメント](python/06_comments.md)
4. [型チェッカの活用](python/07_type_checker.md)
5. [責務分離](python/09_file_roles.md)
6. [アルゴリズム境界](../design/algorithm-implementation-boundary.md)
7. [OOP 境界](./object-oriented-design.md)
8. [命名規約](python/11_naming.md)
9. テスト規約（共通）: [coding-conventions-testing.md](./coding-conventions-testing.md)
10. JAX 補足が必要な場合だけ: [15_jax_rules.md](python/15_jax_rules.md)
11. ベンチマーク方針: [20_benchmark_policy.md](python/20_benchmark_policy.md)
12. 実験ディレクトリ構成: [30_experiment_directory_structure.md](python/30_experiment_directory_structure.md)

## Python ファイル修正後

変更した契約を通る検証を [検証の指針](../../agents/canonical/CODEX_COMPLETION.md#6-validation) で選びます。
型、lint、テスト、docstring の必要な確認を対象範囲で実行し、適用される CI の必須条件は維持します。

## Markdown ファイル修正後

変更文書の owner による検査選択は [md-style-check Procedure](../../agents/skills/md-style-check.md#procedure)
に従います。この Python 入口から別の汎用検査を必須化せず、選択された検査の失敗・実行不能を
他の検査の成功で置き換えません。相対パスと参照先の整合も変更範囲で確認します。
