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
For Lean 4 authoring, use the installed [official Lean skills](../../agents/skills/README.md#external-skill-installation-and-updates).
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

Formalize the declared target in the project's proof environment using the
official Lean skill or the selected checker. Read the exact implementation
source as data rather than executing it to extract obligations. Keep temporary
artifacts in the authorized runtime; record source, checker version and outcome.
Adopt only checked evidence through the project's [trace alignment](check_proof_trace_alignment.md).

For algorithm-derived claims, a single-lemma attempt is only one
candidate proof route. If that route is too strong or fails, do not report the
downstream theorem as false or impossible from that attempt alone. Feed the
attempt back into `$algorithm-proof-exploration` or the project checker as
overlay evidence, then look for a weaker lemma, adjacent graph facts,
code-derived identities, problem witnesses, or an algorithmic-blocker analysis
whose combined certified subgraph can close the target theorem. Adopt
`refuted` or `unprovable_under_assumptions` only when checker-backed evidence
rules out the target under the current theorem scope, not merely one generated
proof route.

Circular conditions that unfold into the target are `projection_only` or `circularity_check`; continue to separate code facts, public Problem/config, backend evidence or a formal theorem. `Condition := Target` cannot witness a certified convergence or finite-stop property. After checking a fragment, update the package-retained trace with the artifact and checker command/version; keep runtime path, arithmetic, residual units, stopping guard and status-projection obligations explicit until their bridge is checked.

## Optional structured RDF/OWL provider

Select Open Ontologies explicitly for RDF/OWL preservation or read-only preview, not natural-language fact checking. [Provider configuration](../../agent-canon-environment.toml) pins source, lockfile digest, license and Lean toolchain for independent `oo-cert` / `oo-horn`. `prepare` fetches/builds on request, directly in the selected environment; Cargo, Elan/Lake and upstream native dependencies (including OpenSSL/libclang) are required. Missing source, toolchain, dependencies or checker is incomplete, without fallback.

```bash
tools/bin/agent-canon formal-proof ontology prepare --runtime-root "$RUNTIME_ROOT"
tools/bin/agent-canon formal-proof ontology verify --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/ontology/claim --source /path/source.ttl \
  --projection /path/slice.ttl --goals /path/goals.ttl --profile owl-rl
tools/bin/agent-canon formal-proof ontology preview --runtime-root "$RUNTIME_ROOT" \
  --out-dir tasks/ontology/preview --base /path/base.ttl \
  --proposed /path/change.ttl --mode delta
```

Use fresh output under the same external runtime. Positive ground-triple goals bind to input and subject certificate digests, provider revision, Lean toolchain, and engine/checker binaries. Distinguish assertions, checked derivation, supplied Horn rules (`--rules PATH`), nonderivation, refusal and checker failure. A derivation proves soundness relative to the chosen graph/rules, not source truth, RDF extraction or full OWL coverage.

Preview mode `delta` takes additions and stages a union with base; `replacement` takes the whole proposed graph. Preview never applies, rolls back or monitors a live store. Report new consequences in the old signature under the pinned table; incomplete scans are undetermined, not a general conservativity proof. The `open_ontology_acceptance` test uses `AGENT_CANON_OPEN_ONTOLOGIES_ROOT` for the pinned checkout and covers assertions, derivations, lost claims and read-only preview.
