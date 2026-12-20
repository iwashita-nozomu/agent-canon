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

The scaffold is `scaffold_only_unverified`; complete it and use the target checker rather than accepting placeholders (`<FORMAL_TARGET>`, `sorry`, `Admitted`). Run from the repo root:

```bash
tools/bin/agent-canon formal-proof --claim-file /path/to/claim.md --target lean \
  --domain "linear algebra" --name spd_quadratic_form_positive \
  --runtime-root "$RUNTIME_ROOT" --out-dir tasks/formal-proof/spd --format markdown
```

Choose an external runtime root via flag or `AGENT_CANON_RUNTIME_ROOT`; an absolute or relative `--out-dir` must resolve beneath it. Omit `--out-dir` to print without writing. Output is the JSON/Markdown plan, `existing_proof_queries.txt`, `literature_queries.txt`, theorem stub and Python trace. `--python-symbol path.py::<symbol>` instead of `--claim-file` parses UTF-8 with `ast.parse` without executing the module, collecting its source path, symbol, signature, branches and returns as obligations/provenance, not proof.

Only the parent may separately adopt reviewed traces into a package with checker evidence. `FORMAL_PROOF_TRACE["library_trace_module_path"]` then follows `__file__`; generation paths are `origin_library_trace_module_path` and `origin_theorem_stub_path`, and a colocated stub is `runtime_theorem_stub_candidate_path`. A retained JSON trace needs package-data declaration; a Python module does not.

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

Circular conditions that unfold into the target are `projection_only` or `circularity_check`; continue to separate code facts, public Problem/config, backend evidence or a formal theorem. `Condition := Target` cannot witness a certified convergence or finite-stop property. After checking a fragment, update the package-retained trace with the artifact and checker command/version; keep runtime path, arithmetic, residual units, stopping guard and status-projection obligations explicit until their bridge is checked.

## Optional structured RDF/OWL provider

Select Open Ontologies explicitly for RDF/OWL preservation or read-only preview, not natural-language fact checking. [Provider configuration](../../agent-canon-environment.toml) pins source, lockfile digest, license and Lean toolchain for independent `oo-cert` / `oo-horn`. `prepare` fetches/builds on request, not in the shared image; Cargo, Elan/Lake and upstream native dependencies (including OpenSSL/libclang) are required. Missing source, toolchain, dependencies or checker is incomplete, without fallback.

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
