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

対象の入口から利用側・状態所有・依存をたどり、変更する symbol の責務と、既存コードが満たさない要求を示します。既存の所有側を直接使う／組み合わせる／拡張する方法を比較します。

- **まとめる**：同じ不変条件、状態、ライフサイクルを複数箇所に散らさない。利用側で単一の操作を追うための層を増やさない。
- **分ける**：独立に変わる設計判断、表現や外部プロトコルを隠す境界、意味を持つ演算があるとき。単なる命名なら private helper を使う。
- **確かめる**：実際の呼び出し、公開入口、依存方向と変更した保証を確認する。重複する規則を所有側へ移し、[利用側を移行](refactor-loop.md#移行と確認)する。独立した方針とテストの oracle は混ぜない。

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
