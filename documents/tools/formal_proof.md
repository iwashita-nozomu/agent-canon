<!--
@dependency-start
contract reference
responsibility Documents formal-proof CLI operator usage and proof-status boundary.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/formal_proof.rs builds proof scaffold artifacts.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/open_ontology.rs invokes and verifies the optional RDF/OWL provider.
upstream environment ../../agent-canon-environment.toml pins the optional provider source and toolchain.
upstream design ../../references/agent-canon-technology-bibliography.md records proof-assistant source evidence.
downstream implementation ../../tests/agent_tools/test_formal_proof.py tests CLI output.
@dependency-end
-->

# formal-proof CLI

## Proof evidence contract

Use the project-supported checker and state the target and assumptions first.
For Lean 4 authoring, use the installed [official Lean skills](../../README.md#lean-4の公式スキル任意).
For an implementation claim, bind evidence to the public inputs, selected path,
observable output and current source revision. An abstract claim needs no
implementation extraction. A scaffold, compilation, graph edge or unchecked
proof escape is not evidence for the target. Record the checker and trusted axioms;
do not weaken the target or modify production code just to make a proof pass.

| Status | Evidence |
| --- | --- |
| `verified` | The declared target checks under the stated trust basis. |
| `refuted` | A checked counterexample is realizable in the intended setting. |
| `unprovable_under_assumptions` | A checked model of the premises falsifies the target, without establishing realizability. |
| `unproven` | The proof search did not establish a result. |
| `incomplete` | The formalization, extraction, checker, or implementation link is missing or failed. |

### After a counterexample

Retain the witness. Check compatibility with the full setting before changing
premises. If an abstraction admitted an impossible case, justify the missing
relation from the intended setting and recheck the original property. A witness
of measure zero can still refute a universal claim.

## Reader Map

- Owns the operator usage and proof-status boundary for `formal-proof CLI`.
- Main path: the opening description defines purpose, followed by the command
  example, output behavior, and proof-status limits.
- Read this before generating proof-planning scaffolds from natural-language
  claims or Python symbols.
- Boundary: the tool scaffolds proof obligations; proof validity remains with
  the target proof assistant and formal-proof workflow.

`formal-proof CLI` turns a natural-language mathematical claim, or a selected
Python symbol parsed through `ast.parse`, into a proof-planning scaffold. It
does not prove the claim. Its output status is
`scaffold_only_unverified` until a target proof assistant checks a completed
formalization without placeholders such as `<FORMAL_TARGET>`, `sorry`, or
`Admitted`.

Use it from the repository root.  Writing a scaffold is an explicit runtime
operation: choose a runtime root outside the checkout and place `--out-dir`
below that root.  There is no source-local `reports/` fallback.

```bash
RUNTIME_ROOT=/abs/path/to/external/agent-canon-runtime/<run>
tools/bin/agent-canon formal-proof \
  --claim-file /path/to/claim.md \
  --target lean \
  --domain "linear algebra" \
  --name spd_quadratic_form_positive \
  --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/formal-proof/spd \
  --format markdown
```

`--out-dir` may also be an absolute path, but it must resolve below
`--runtime-root` (or `AGENT_CANON_RUNTIME_ROOT`) and outside the AgentCanon
checkout.  A write request without that external capability fails before any
directory is created.  The read-only planner route can omit `--out-dir` and
prints the plan to stdout.

The output directory contains:

- `formal_proof_plan.json`
- `formal_proof_plan.md`
- `existing_proof_queries.txt`
- `literature_queries.txt`
- a target-language theorem scaffold such as `spd_quadratic_form_positive.lean`
- an importable Python trace module such as
  `spd_quadratic_form_positive_proof_trace.py`

For implementation-derived proof planning, pass a Python source reference:

```bash
tools/bin/agent-canon formal-proof \
  --python-symbol path/to/algorithm.py::<implementation_symbol> \
  --target lean \
  --domain "<mathematical domain>" \
  --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/formal-proof/<topic> \
  --format markdown
```

With `--python-symbol`, the tool reads the file as UTF-8 and does not import or
execute the module. The plan records source path, source symbol, a signature
summary, and additional obligations for extracted branch and return-expression
structure. These fields are provenance and planning evidence only, not proof
evidence.

The generated trace is runtime evidence.  The formal-proof tool never writes
it into a project package or the AgentCanon checkout.  If a project later
decides to retain a checked trace as package data, that is a separate,
explicit project-owned mutation after review; copy only the selected artifact
and record its checker receipt.

```python
from my_package.proof_traces.spd_quadratic_form_positive_proof_trace import (
    FORMAL_PROOF_TRACE,
)

assert FORMAL_PROOF_TRACE["status"] == "scaffold_only_unverified"
```

When imported, the generated module rewrites
`FORMAL_PROOF_TRACE["library_trace_module_path"]` from its own `__file__`, so
that field points to the installed package location. The generation-time paths
are preserved separately as `origin_library_trace_module_path` and
`origin_theorem_stub_path`. If the theorem stub is distributed beside the trace
module, `runtime_theorem_stub_candidate_path` points to the co-located installed
stub candidate.

If a project stores JSON traces instead of Python trace modules, its
`pyproject.toml` must include those JSON files as package data. The generated
Python trace module avoids that extra packaging requirement.

The generated query files are inputs for the project checker and
`$literature-survey`. Search formal libraries and existing proofs before writing
new lemmas. Verification authority remains with the target checker command
reported in the plan, for example:

```bash
tools/bin/agent-canon lean-proof-env check-file \
  --env-dir "$RUNTIME_ROOT/tasks/formal-proof/lean-proof-env" \
  --lean-file "$RUNTIME_ROOT/tasks/formal-proof/spd/spd_quadratic_form_positive.lean" \
  --execute
```

The Lean environment and its cache are runtime state and must use that same
external root; do not pass a checkout-local `reports/`, `target/`, or package
directory as `--env-dir`.  Other checker routes are `isabelle process`,
`coqc`, `z3`, or `cvc5`.  Lean stubs should use the
AgentCanon Mathlib/Aesop proof environment unless the theorem package itself
owns a Mathlib-based theory.

For algorithm-derived claims, a generated single-lemma scaffold is only one
candidate proof route. If that route is too strong or fails, do not report the
downstream theorem as false or impossible from that scaffold alone. Feed the
attempt back into `$algorithm-proof-exploration` or the project checker as
overlay evidence, then look for a weaker lemma, adjacent graph facts,
code-derived identities, problem witnesses, or an algorithmic-blocker analysis
whose combined certified subgraph can close the target theorem. Adopt
`refuted` or `unprovable_under_assumptions` only when checker-backed evidence
rules out the target under the current theorem scope, not merely one generated
proof route.

When proof graph structural analysis finds a condition that closes only by
unfolding into the target predicate itself, classify it as `projection_only` or
`circularity_check`, not as a substantive necessary/sufficient condition. Such
nodes are useful because they identify the public return projection or stopping
scalar, but the graph must continue to a separate non-circular edge rooted in
code facts, public `Problem` / config inputs, backend evidence, or a formal
library theorem. A certified convergence or finite-stop subgraph must not rely
on `Condition := Target` as its terminal problem-class witness.

When a scaffold becomes a checked proof fragment, keep the package-retained
trace current instead of leaving the evidence only in a work log. Add the
checked theorem or solver artifact to the trace module, record the checker
command and version, and keep any remaining implementation-instantiation
obligations as explicit proof boundaries. Do not let a checked mathematical
fragment imply that the corresponding runtime code path, residual unit,
stopping guard, backend arithmetic, or final-status projection has also been
instantiated unless that bridge is separately checked.

## Optional structured RDF/OWL provider

Use Open Ontologies only when the caller explicitly selects structured RDF/OWL
claims or a read-only ontology change preview. It is an optional provider under
the existing `formal-proof` entrypoint; it is not applied to ordinary prose or
natural-language fact checking.

The optional provider record in
[`agent-canon-environment.toml`](../../agent-canon-environment.toml) fixes the
source revision, Cargo lockfile digest, MIT license, and Lean toolchain. The
provider is fetched and built only when `prepare` is explicitly selected; it is
not installed in the shared image. The source is fixed to
[`fabio-rovai/open-ontologies` revision `2ecb50c2ca7e99778d767251ec8ca64146c1669f`](https://github.com/fabio-rovai/open-ontologies/tree/2ecb50c2ca7e99778d767251ec8ca64146c1669f).
The selected source is MIT licensed and builds the engine with Cargo and the
independent `oo-cert` / `oo-horn` checkers with the source-pinned Lean 4.33.1
toolchain. The selected machine needs Cargo, Elan/Lake, and the native build
dependencies required by that source, including OpenSSL development files and
libclang. Missing dependencies cause an incomplete result rather than a
fallback checker. First prepare a private external runtime root:

```bash
RUNTIME_ROOT=/abs/path/to/external/agent-canon-runtime
tools/bin/agent-canon formal-proof ontology prepare \
  --runtime-root "$RUNTIME_ROOT"
```

For claim preservation, pass a source graph, a retrieved projection, and a
graph containing positive ground triple claims. Select a fresh `--out-dir`
below the same external runtime root for each run:

```bash
tools/bin/agent-canon formal-proof ontology verify \
  --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/ontology/preservation-001 \
  --source /path/to/source.ttl \
  --projection /path/to/retrieved-slice.ttl \
  --goals /path/to/claims.ttl \
  --profile owl-rl
```

The result keeps asserted claims, Lean-checked derivations, supplier-rule
derivations, claims not derived under the selected profile, refusals, and
checker failures distinct. A positive derivation is checked against the
certificate produced for that same input; the report records input digests,
certificate subject digests, source revision, Lean toolchain, and engine and
checker binary digests. `--rules PATH` selects a supplied Horn rule table; any
accepted conclusion is conditional on those rules.

For an ontology preview, `--mode delta` means the proposed graph contains only
additions; `--mode replacement` means it is the complete proposed graph. The
provider evaluates a delta by loading the base and additions into an isolated
store, writing their union below `--out-dir`, then asking Open Ontologies for a
read-only plan. It never invokes apply, rollback, monitor, or a live ontology
store:

```bash
tools/bin/agent-canon formal-proof ontology preview \
  --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/ontology/preview-001 \
  --base /path/to/base.ttl \
  --proposed /path/to/additions.ttl \
  --mode delta
```

The preview reports new consequences under Open Ontologies' pinned rule table
and its old signature. A truncated or unrun scan is undetermined. This is not a
general OWL conservativity proof. The Lean checker proves derivation soundness
relative to its asserted graph and rule semantics; it does not establish source
document truth, natural-language-to-RDF fidelity, or completeness for all OWL
rules. If the pinned source, compiler, checker, or required environment is
unavailable, the command fails as incomplete and does not emit a verified
claim.

The end-to-end fixture covers an asserted claim, a derived claim, a lost claim,
and a domain-change preview. Run it against the same pinned provider checkout:

```bash
AGENT_CANON_OPEN_ONTOLOGIES_ROOT=/path/to/open-ontologies \
  cargo test --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml \
  --test open_ontology_acceptance -- --ignored --nocapture
```
