<!--
@dependency-start
contract reference
responsibility Documents the canonical full-expansion C++ template source to Lean evidence route.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_template_to_lean.rs expands C++ source roots into Lean.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_source_canonical_ir.rs extracts the C++ source envelope.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/operational_ir_to_lean.rs renders complete operational IR.
downstream implementation ../../tests/agent_tools/test_cpp_template_to_lean.py validates the single CLI route.
downstream design ../../tools/README.md lists proof and algorithm tool routes.
@dependency-end
-->

# cpp-template-to-lean

One canonical command expands a C++ template root, checks all reachable static paths and renders Lean evidence. Do not hand-chain the internal extract/render tools.

## Reader Map

Use this command for C++ source; use [the generic renderer](operational_ir_to_lean.md) only with an existing expanded IR.

## Command

```bash
tools/bin/agent-canon cpp-template-to-lean \
  --root . \
  --cpp-symbol include/algorithm.hpp::solve \
  --namespace Generated.CppSolve \
  --module-name SolveOperationalIr \
  --out lean/cpp_solve/Generated/SolveOperationalIr.lean \
  --record-out reports/cpp-source-ir/solve.json
```

`--cpp-symbol` uses `path.cpp::qualname` syntax. C++ `::` separators are
normalized to dotted source symbols in the generated record, so
`include/algorithm.hpp::Stepper::step` becomes `Stepper.step`.

When `--out` is omitted, generated Lean text is written to stdout. When
`--record-out` is supplied, the fully expanded C++ source-canonical JSON record
is also written. That JSON artifact is useful for repair and theorem-graph
projection, but the accepted C++ to Lean route is still this single command.

## Expansion And Coverage Contract

Resolve `--cpp-symbol`, extract the [source envelope and thin IR](cpp_source_canonical_ir.md#output-contract), enumerate reachable paths and apply the [renderer coverage gate](operational_ir_to_lean.md#command). Incomplete coverage returns `incomplete operational coverage` without Lean output; requested JSON may still be written for repair.

## Output Contract

The optional JSON is the [source envelope](cpp_source_canonical_ir.md#output-contract); Lean definitions follow the [renderer contract](operational_ir_to_lean.md#output-contract).

## Boundary

Loop evidence covers static skip/enter with condition and source lines, not dynamic unrolling. See [renderer scope](operational_ir_to_lean.md#boundary) and the project's [proof evidence contract](formal_proof.md#proof-evidence-contract) for targets, assumptions, bridge lemmas and checker status.
