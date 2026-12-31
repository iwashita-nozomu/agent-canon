# code-decomposition

<!--
@dependency-start
contract skill
responsibility Selects coherent boundaries for functions, types, files, and modules from actual code and contracts.
upstream design ../../documents/conventions/software-engineering-principles.md simplicity, reuse, and abstraction criteria
downstream design codex-task-workflow.md boundary decisions in implementation
downstream design refactor-loop.md boundary decisions in structural refactoring
@dependency-end
-->

## Decide the boundary

公開 API が返す結果と、そのために保存する情報を分けます。保存の要否は、実際の[利用頻度と計算量](../../documents/conventions/software-engineering-principles.md#workload-and-scale-before-mechanism)から判断します。例えば原稿を何度も編集し、完成時に一度印刷するなら、その場で版面を作れば済みます。編集のたびに版面を更新する処理と保管先は[まとめて除けます](refactor-loop.md#削減の判断)。毎回の表示に応答時間の保証があれば、その保証に必要な情報を保持します。

C++ の配置は[コーディング規約の「名前空間」](../../documents/conventions/coding-conventions-cpp.md#名前空間)に従います。

- 同じ不変条件を守る操作はまとめます。引数を転送するだけの内部関数は、直接呼び出す方が明快なら統合します。
- 変更理由が異なる規則は分け、外部プロトコルの詳細は境界の内側に置きます。まとまった演算には private 関数で名前を付けられます。
- [統合と移行](refactor-loop.md#移行と確認)の前後で、実際の呼び出し、公開入口、依存方向と保証を照合します。

## Sources

- [Parnas, *On the Criteria To Be Used in Decomposing Systems into Modules* (1972)](https://doi.org/10.1145/361598.361623)
  grounds boundaries in design decisions a module can hide.
- [Stevens, Myers, and Constantine, *Structured Design* (1974)](https://doi.org/10.1147/sj.132.0115)
  relates the coherence within a module to the strength and complexity of
  its connections with other modules.
- Use the language guide for the affected layout or interface. The
  [Rust Book](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html)
  separates file placement from the module tree, and the
  [Rust Reference](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
  defines visibility. The
  [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines#S-source)
  cover source interfaces and include cycles.
  [Python's PEP 8](https://peps.python.org/pep-0008/#public-and-internal-interfaces)
  explains how to distinguish supported interfaces from internal names.
