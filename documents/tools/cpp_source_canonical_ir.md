<!--
@dependency-start
contract reference
responsibility Documents the native cpp-source-canonical-ir command and output contract.
downstream implementation cpp_template_to_lean.md owns the canonical C++ to Lean route.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/cpp_source_canonical_ir.rs extracts C++ source-canonical IR.
downstream implementation ../../tests/agent_tools/test_cpp_source_canonical_ir.py validates C++ source extraction.
@dependency-end
-->

# cpp-source-canonical-ir

Extracts a source-only C++ envelope with thin operational IR; a diagnostic component of [cpp-template-to-lean](cpp_template_to_lean.md), not its replacement.

## Reader Map

For full C++ expansion and Lean output use the [canonical command](cpp_template_to_lean.md#command).

## Command

```bash
tools/bin/agent-canon cpp-source-canonical-ir \
  --root . \
  --cpp-symbol include/algorithm.hpp::solve \
  --format json \
  --out reports/cpp-source-ir/solve.json
```

`--cpp-symbol` uses `path.cpp::qualname` syntax. C++ `::` separators are
normalized to dotted source symbols in the emitted record, so
`include/algorithm.hpp::Stepper::step` becomes `Stepper.step`.

## Output Contract

`agent-canon.cpp-source-canonical-ir.v1` includes requested `root`, `source_root` location/span/hash/signature/warnings, `public_interface`, extracted `source_facts` and `operational_ir` (`agent-canon.thin-operational-ir.v2`: functions, regions, operations, expansion edges, paths and coverage). Operation kinds are Function, Let, Call, If, While, Case, Tuple, Projection, Primitive and Return. Function bodies form regions; resolved calls get `call_target` edges and unresolved external calls remain primitive rows in `coverage.unresolved_call_targets`.

For each reachable parsed function, emit `code_paths` as the Cartesian product of visible static alternatives: straight line, if then/else, loop skip/enter, and shallow switch case/default. This is path-shape evidence, not unrolling.

## Boundary

No StableHLO/backend trace, proof obligations, theorem slice, backend assumptions or Lean file. Missing expansion/region/paths requires repair, not approval; see [the coverage gate](cpp_template_to_lean.md#expansion-and-coverage-contract).
