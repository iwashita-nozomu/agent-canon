<!--
@dependency-start
contract reference
responsibility Documents check-proof-trace-alignment operator usage.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/check_proof_trace_alignment.rs checks proof trace anchors.
upstream design formal_proof.md defines proof trace alignment policy.
downstream implementation ../../tests/agent_tools/test_check_proof_trace_alignment.py tests CLI behavior.
@dependency-end
-->

# check-proof-trace-alignment

Run from the repository root:

```bash
agent-canon check-proof-trace-alignment --root . \
  --trace-module python/<package>/proof_traces/<claim>_proof_trace.py
```

The [CPython provider](../../tools/runtime/python-provider/README.md) loads the existing `FORMAL_PROOF_TRACE` and parses source; Rust validates checked-fragment locators, existing source files and AST symbol anchors, required/forbidden tokens, normalized required expression patterns and optional branch/return bounds. A pass checks trace-to-code alignment, not theorem validity or `proof_status=verified`. The target checker must establish the theorem without escapes.

Stable output fields: `PROOF_TRACE_ALIGNMENT`, `PROOF_TRACE_ALIGNMENT_CONTRACTS`, `PROOF_TRACE_ALIGNMENT_ANCHORS`, `PROOF_TRACE_ALIGNMENT_FINDINGS`. Use `--format json` for structured findings.
