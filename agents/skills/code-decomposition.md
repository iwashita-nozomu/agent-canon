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

利用側の読み書きと依存方向をたどり、同じ事実の管理を一か所に集めます。例えば、元の行列と転置したコピーが食い違うなら、転置ビューで[二重管理を解消](refactor-loop.md#削減の判断)できるかを考えます。別の表現を保持する理由は、必要な寿命、復旧、計算量などの制約から判断します。

C++ の配置は[コーディング規約の「名前空間」](../../documents/conventions/coding-conventions-cpp.md#名前空間)に従います。

- 同じ不変条件や状態を扱う操作は、その管理箇所に集めます。呼び出し元が一つで引数を転送するだけの関数は、呼び出し元への統合も候補です。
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
