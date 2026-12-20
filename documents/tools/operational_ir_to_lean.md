<!--
@dependency-start
contract reference
responsibility Documents the native operational-ir-to-lean CLI and output contract.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/operational_ir_to_lean.rs renders Lean evidence definitions.
upstream design cpp_source_canonical_ir.md defines the C++ source envelope.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_template_to_lean.rs owns the canonical C++ template source route.
downstream implementation ../../tests/agent_tools/test_operational_ir_to_lean.py validates the renderer.
@dependency-end
-->

# operational-ir-to-lean

Render an already-expanded thin IR to dependency-free Lean evidence. C++ template roots use [cpp-template-to-lean](cpp_template_to_lean.md) so extraction, coverage and render are kept together.

## Reader Map

Use this low-level renderer for diagnostics/non-C++ wrappers and proof artifacts already owning expansion.

## Command

```bash
tools/bin/agent-canon operational-ir-to-lean \
  --ir reports/cpp-source-ir/solve.json \
  --namespace Generated.CppSolve \
  --module-name SolveOperationalIr \
  --out lean/cpp_solve/Generated/SolveOperationalIr.lean
```

`--ir` may point to either:

- a direct `agent-canon.thin-operational-ir.v2` JSON record; or
- an envelope containing an `operational_ir` object, such as
  `agent-canon.cpp-source-canonical-ir.v1`.

This input mode is intended for diagnostics, non-C++ wrappers, and proof
artifacts that already own the expansion record. It is not the canonical C++ to
Lean user route.

When `--out` is omitted, Lean text is written to stdout. `--module-name` is
optional and defaults from root metadata when available.

Generation requires complete operational coverage. The renderer fails before
writing Lean when `coverage.unresolved_call_targets` is non-empty,
`coverage.unassigned_op_count` is nonzero,
`coverage.unmapped_code_path_functions` is non-empty, `coverage.code_path_count`
does not cover all reachable functions, or the required completeness fields are
absent.

## Output Contract

Lean definitions retain input schema/provenance, public-interface and source facts if present, operations/functions/regions/edges, static paths/decisions and structural coverage counters. Output has empty `unresolvedCallTargets` and `unmappedCodePathFunctions` plus `codePathCoverageComplete` and Boolean `coverageComplete`. Preserve nonstandard operation/coverage metadata as key-value data, not semantics.

## Boundary

This is implementation-shape evidence, not C++ correctness, arithmetic, progress, termination, residual/certificate or backend proof. Select a public-root theorem and checker-backed obligations using the [proof evidence contract](formal_proof.md#proof-evidence-contract).
