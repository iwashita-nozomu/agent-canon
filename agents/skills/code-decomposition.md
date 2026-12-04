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

Use when adding or moving a responsibility, or deciding whether to split,
combine, or keep functions, types, files, or modules. Start with the affected
entry point and read its callers, state ownership, and dependencies. Identify
the guarantee the code provides and a concrete change that could affect it.

- **Keep together** code that enforces the same invariant or owns the same
  state and lifecycle. Combine fragments when callers must navigate several
  layers to understand one operation or when a change repeatedly crosses the
  same boundary.
- **Split** when a function can name and express a meaningful sub-operation
  or a module can own an independently changing design decision behind a
  focused interface. Let callers express what they need while the owner hides
  representation, algorithm, or external protocol details. Extend an existing
  owner when it already provides the needed responsibility.
- **Compare the resulting code.** For the concrete change, compare where
  edits would land, what the caller would need to know, and which dependencies
  would cross each candidate boundary. Prefer the arrangement with a clearer
  call path, fewer exposed details, and one owner for each invariant. Use file
  length as a cue to inspect the code. Apply the repository's language and
  layout conventions after deciding the logical boundary.

For example, keep the steps that validate and commit an update with the state
that owns its invariant. An input format that can change independently can live
in an adapter that translates it to the owner's existing input type. A private
helper can name a meaningful step without introducing a new module or API.

Confirm the chosen boundary against real callers and imports, including public
entry points, dependency direction, hidden details, and ownership guarantees
affected by the move. Use the owning workflow's existing validation for the
affected behavior.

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
