# AgentCanon responsibility rationale
<!--
@dependency-start
contract design
responsibility Canonical rationale and activation boundaries for reusable AgentCanon skills, gates, workflows, diagnostics, and durable issue publication.
upstream design README.md design canon index
upstream design ../conventions/software-engineering-principles.md shared engineering decision precedence
upstream design ../../PHILOSOPHY.md shared design principles
downstream design ../../agents/skills/README.md skill authoring and review entry
downstream design ../../agents/canonical/skills.md official skill authoring route
downstream design ../../agents/skills/structure-planning.md consumes structure and visualization activation rationale
downstream design ../../agents/skills/report-writing.md consumes report semantics and finding-closure rationale
downstream design ../../agents/skills/test-design.md consumes regression-test admission rationale
downstream design ../../agents/skills/change-review.md consumes durable-finding escalation and OOP-review rationale
downstream design ../../agents/skills/python-review.md consumes Python readability and OOP-review activation rationale
downstream design ../../agents/skills/pr-processing.md consumes queue-planning activation rationale
downstream design ../../agents/skills/html-output.md consumes HTML artifact-versus-serving boundary
downstream design ../../agents/skills/structure-refactor.md consumes drift-repair and review-scope rationale
downstream design ../../agents/skills/task-routing.md consumes routing-state rationale
downstream design ../../agents/skills/md-style-check.md demonstrates operative steps and their reasons
downstream design ../../agents/skills/empirical-prompt-tuning.md evidence-based candidate revision and retention
downstream design ../../agents/skills/research-workflow.md selection data and final evaluation boundary
@dependency-end
-->

## Purpose

A responsibility applies only when the requested or changed behavior can reach the failure it prevents. Non-selection is not validation evidence. Task-specific reduction decisions stay in their Issue/PR; this document keeps the reusable rationale.

## Skill procedure derivation

Keep common constraints in their common owner and reusable procedures in the existing owning Skill. Derive the next action, observation, decision, branch, recovery and completion from the actual conditions; do not introduce a fixed schema or a new Skill per rule. Availability is not activation. A selected host Skill owns its procedure and installation/discovery; AgentCanon owns only its local input, result and acceptance boundary, not a copy or catalog entry.

For a material procedure change, record the premise and why it justifies the affected branch/order/check in the existing design. Before removing a requirement, identify the guarantee and its existing owner or the lack of a reachable failure. Keep a short operational reason next to the decision; link to the derivation. Distinguish static, reasoned and observed evidence, preserve authority and safety, and apply [KISS/YAGNI](../conventions/software-engineering-principles.md#sep-06-kiss). Wording-only edits and ordinary use do not require design-history work.

For a tool in the [shared runtime](../../agents/skills/agent-canon-bootstrap.md#command-shape) needing writes, use a task-specific path in that runtime via the invocation's setting. Source and private-home mounts may be read-only. This does not change native project paths or set a global cache rule.

## Evidence-based instruction revision

Evaluate a candidate before adoption, retain the incumbent on insufficient evidence or regression, and freeze the selected revision before independent evaluation. Changes in score for identical output are execution variability. Evidence used for revisions is selection data, even when called a holdout or supplied by a different reviewer ([#1586](https://github.com/iwashita-nozomu/agent-canon/issues/1586)). Respect existing evaluation and approval boundaries.

[Rethinking Self-Evolving Agent Skills](https://arxiv.org/html/2608.02636v1) motivates incumbent retention and the independent split. [ACE](https://arxiv.org/html/2510.04618v1), [MCE](https://arxiv.org/html/2601.21557v1) and [Write, Execute, Refine](https://arxiv.org/html/2608.17587v1) motivate local edits, reusing task records and contrasting comparable traces when available. They do not establish improved AgentCanon performance or require model training, paired runs, fixed teams or search budgets.

## Validation selection and remote execution

Changed paths, operation mode, and repository profile select semantic validation responsibilities once. Focused PR validation exists to distinguish the changed contract from a regression; repository-wide/full-confidence validation exists for cross-surface integration, manual acceptance, and mainline confidence. Remote GitHub Actions exist to replay the selected responsibility in a clean environment, not to add an independent path classifier or to execute unrelated toolchains.

Diagnostic products such as runtime dashboards aggregate evidence that a single PR cannot observe. They therefore belong to schedule/manual diagnostics unless their own schema or generator is changed. Local deterministic classifiers belong to local/unit validation unless a remote environment adds an observable contract.

## Issue and mirror responsibility

Durable issue publication exists so a blocking or recurrent finding that cannot be closed in the current change is not lost when review ends. A finding should be promoted to a durable issue only when it is outside the current owner/scope, recurs, needs later work, or otherwise outlives the review. Findings fixed in the current diff, rejected hypotheses, and ordinary review questions do not require issue lifecycle state.

Local issue/schema validation and remote GitHub reconciliation are separate responsibilities. Remote mirror reconciliation belongs to publication/main/manual synchronization where remote state matters; unrelated PRs should not require authenticated remote reconciliation.

## Structure planning and visualization

Before substantive drafting, use or complete the ordered outline and evidence. A bounded edit keeping that structure needs no new outline. Reserve a structural-decision record for unsettled ownership, reader routes, source, split/merge or validation topology; ordinary outlines need no packet, graph, skip receipt or new approval.

Use diagrams only when they clarify state, ownership, dependency or flows beyond text/tables; render and read back selected diagrams only. Prose/flow diagnostics address a concrete ambiguity, not a default gate.

## Experiment and object-design responsibility

Experiment correctness is primarily hypothesis, inputs, method, environment, metrics, outputs, and reproducibility. OOP responsibility mapping is selected only when stateful objects, plugin/factory boundaries, mutation ownership, or dependency direction are part of the experiment's risk. Pure numerical functions, scripts, and simple benchmarks do not need an invented object model.

Experiment run identity/state has one owner: the experiment lifecycle. Result artifact identity, checksum, and role have one artifact owner. Reporting and publication are optional consumers chosen by the requested operation; wrappers must not re-own the same run state or force producer-specific artifacts that were never generated.

## Report writing and finding closure

A report exists to connect reader-relevant claims to evidence while separating observations, inferences, material limitations, and next actions. These are semantic obligations, not a fixed heading count. Compact reports may satisfy them with paragraphs or tables; external/audit reports may choose stronger structure when the reader contract requires it.

A report may close when accepted blocking findings are zero. Style/advisory findings, demonstrated false positives, and explicitly out-of-scope findings may remain with a short reason. Checker convergence to an empty raw finding set is not the termination predicate.

## Test design

A regression test must identify the contract/behavior under test, a reachable counterexample or already-reproduced failure, and a stable decidable oracle. Additional mechanism traces are useful when the case is ambiguous or algorithmically complex, but fixed five-stage provenance fields are not required for every test.

An existing public failing input or reproduction is itself reachability evidence. A separate null-hypothesis packet is needed only when reachability is genuinely unresolved.

## Review, Python readability, and OOP/SOLID

Review findings are classified by severity, reachability, evidence, and resolution. Durable issue routing is independent from whether a row is a valid review finding.

OOP/SOLID review exists when inheritance/substitutability, dependency inversion, responsibility ownership, or a public object model changes. A Python class/dataclass/type annotation alone is not sufficient activation evidence. Python readability findings are blocking only when they expose concrete maintenance or dependency failures such as cycles, duplicated ownership, or public/private ambiguity; helper physical ordering is guidance, not an API/correctness gate.

## PR queue planning and agent topology

Queue snapshots and dependency DAGs exist when multiple PRs/issues interact through source→pin order, conflict order, or publication dependencies. A single independent PR needs only its own base/head/diff/check/authority state.

Multi-agent execution starts with one owner. Independent work, competing hypotheses,
verification value, and write contention determine whether to delegate.

## Write controls

Write safeguards are selected from operation properties. Local/reversible writes may proceed without ceremonial two-phase commit. Bounded remote/reconcilable writes require fresh identity, authority, preconditions, and readback appropriate to the API. Irreversible, high-impact, destructive, or shared-mutable writes require stronger controls such as explicit approval, conflict prevention, or single-writer ownership. Do not emulate unsupported transaction phases merely to produce receipts.

## HTML artifact and serving boundary

HTML output owns the artifact and validation needed to ensure the reader can open and interpret it. Starting an HTTP server, binding a port, and publishing a local/external URL are delivery operations and occur only when preview/serve/publication is explicitly requested. Closeout evidence records artifact identity, provenance, and selected validation; optional operations are recorded only when actually performed.

## Routing state

Task routing has one authoritative selected-skill set plus evidence-backed deferred candidates. Historical aliases may be compatibility reads, but new consumers must not treat ACTIVE/DEFERRED/MATCHED/RELATED variants as independent sources of truth. Candidates do not execute until their activation evidence is satisfied.

## Structure repair and review scope

Known deterministic drift with a known owner, expected state, canonical repair command, and readback is state reconciliation: detect, repair, read back, resume. Full structure planning is reserved for ambiguous ownership, mixed sources, overlapping scope, or multiple plausible target layouts.

Structure review follows the reachable responsibility boundary: changed subtree, direct consumers/reverse edges, and the affected owner boundary. Recursive full-tree evidence is selected for root ownership changes, broad moves, or concrete overlap/uncovered-path evidence. Routine README/path/link changes do not require prose-graph execution unless direct review leaves a specific reader-flow hypothesis unresolved.

## Coordination and runtime bundles

Run bundles exist for work that genuinely needs role/write-scope coordination across multiple owners or shared mutable state. Bundle bootstrap is a local explicit operation. A remote workflow that only creates and uploads a bundle does not by itself constitute multi-agent coordination.
