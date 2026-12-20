<!--
@dependency-start
contract reference
responsibility Documents formal-proof CLI operator usage and proof-status boundary.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/open_ontology.rs invokes and verifies the optional RDF/OWL provider.
upstream environment ../../agent-canon-environment.toml pins the optional provider source and toolchain.
upstream design ../../references/agent-canon-technology-bibliography.md records proof-assistant source evidence.
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/open_ontology_acceptance.rs checks ontology routing and evidence.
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

For mathematical or implementation claims, formalize the target in the
project's proof environment. Use the official Lean skills for Lean; use the
project's checker for Isabelle, Coq or SMT-LIB. No unverified stub or
source-derived claim is published as proof evidence. Keep temporary artifacts
in the authorized runtime, not the source checkout or project package.

For an implementation proof, read the exact source and symbol as data;
inspect its branches, returns and observable contract without importing or
executing a target Python module merely to read it. Search existing lemmas and
[literature](../../agents/skills/literature-survey.md) when relevant. Record the
proof source, checker version and outcome. Adoption of a checked trace into a
package is a separate project-owned write after review; use
[trace alignment](check_proof_trace_alignment.md) for the retained trace.

For algorithm-derived claims, one proof attempt may be too strong or fail.
Do not report the theorem as false or impossible from that attempt alone. Feed the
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

When a proof fragment is checked, keep the package-retained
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
