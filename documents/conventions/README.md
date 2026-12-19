<!--
@dependency-start
contract policy
responsibility Documents コーディング規約索引 for this repository.
upstream design ../rule/README.md document rule canon
downstream design ./software-engineering-principles.md language- and paradigm-neutral engineering principles
downstream design ./object-oriented-design.md OOP and SOLID specialization
@dependency-end
-->

# コーディング規約索引

機能実装、不具合修正、リファクタリング、コードレビューでは、対象の判断に関係する共通規約を参照します。
言語や実装系に固有の判断には、該当する補足規約を使います。

## 共通規約

- ソフトウェア工学原則は該当節だけを開きます。
  [契約](software-engineering-principles.md#sep-01-contract-first)、
  [責務](software-engineering-principles.md#sep-03-separation-of-concerns-and-single-responsibility)、
  [再利用](software-engineering-principles.md#sep-08-dry-and-abstraction-admission)、
  [変更単位](software-engineering-principles.md#sep-09-evidence-bounded-complete-owning-unit)、
  [検証](software-engineering-principles.md#sep-11-testability-and-validation-selection)。
  その他は[原則一覧](software-engineering-principles.md#原則一覧)から選びます。
- [文書規約](../rule/README.md)
  - filename、配置、構成判断の共通規約
- [coding-conventions-project.md](coding-conventions-project.md)
  - repo-wide の共通運用、Markdown 書式修正、Bash 配置ルールの正本
- [coding-conventions-testing.md](coding-conventions-testing.md)
- [coding-conventions-reviews.md](coding-conventions-reviews.md)
- [coding-conventions-experiments.md](coding-conventions-experiments.md)

## 補足規約

- [オブジェクト指向設計方針](object-oriented-design.md)
  - class、state、inheritance、composition、`Protocol`、SOLID が実際に変更される場合の専門規約
- [DOCSTRING_GUIDE.md](DOCSTRING_GUIDE.md)
  - **最初に読む正本**: semantic contract、canonical template skeleton、sparse trace、
    projection route、review decision matrix
- [coding-conventions-house-style.md](coding-conventions-house-style.md)
- [coding-conventions-python.md](coding-conventions-python.md)
- [coding-conventions-cpp.md](coding-conventions-cpp.md)
- [coding-conventions-logging.md](coding-conventions-logging.md)

## 参考補助

- [20_benchmark_policy.md](python/20_benchmark_policy.md)
- [30_experiment_directory_structure.md](python/30_experiment_directory_structure.md)

## 運用

- 新しい規約を追加する場合はこの索引へリンクを追加します。
- repo 全体の入口では、言語固有規約や OOP / SOLID を既定にしません。
- framework 固有の補足は、実際にその framework を使う repo だけで参照します。
- 一般原則を skill、workflow、language convention へ全文複製せず、正本の clause を参照します。
