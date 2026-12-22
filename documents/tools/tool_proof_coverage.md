<!--
@dependency-start
contract reference
responsibility Documents the tool proof coverage checker.
upstream design ../../tools/catalog.yaml structured AgentCanon tool catalog.
upstream design lean_capability_matrix.md Lean capability routing policy.
upstream design formal_proof.md formal proof status policy.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_proof_coverage.rs reports proof coverage.
downstream implementation ../../tests/agent_tools/test_tool_proof_coverage.py tests checker behavior.
@dependency-end
-->

# Tool Proof Coverage

Report catalog proof evidence, not tool correctness or a universal Lean backlog. Ordinary tests and runtime assumptions do not constitute a Lean proof.

## Contract

Output separates intended-behavior status, performance status/model and the next missing witness. Default runs classify the catalog. Use `tool-proof-coverage --tool-id <catalog-id> --require-lean-verified` for selected proof requirements; strict mode without IDs is a typed selection error. Missing/unavailable evidence is failure for the selected tool.

## Verified Proof Metadata

A catalog entry may declare a checked Lean proof using a `proofs` block:

```yaml
proofs:
  behavior:
    status: lean_verified
    theorem: ToolBehavior
    artifact: proofs/tool_behavior.lean
    checker: lake env lean proofs/tool_behavior.lean
    checked: true
```

`lean_verified` requires a theorem name, proof artifact, checker command, and
`checked: true`. The proof artifact must not contain proof escape hatches such
as `sorry`, `admit`, or unchecked `axiom`.

## Output

Select `--format markdown` or `--format json` for structured output; compact text reports `TOOL_PROOF_COVERAGE` plus `_TOOLS`, `_BEHAVIOR_LEAN_VERIFIED`, `_PERFORMANCE_LEAN_VERIFIED`, and `_FINDINGS`.
