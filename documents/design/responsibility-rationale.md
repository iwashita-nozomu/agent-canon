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

Select once from path, operation and profile: focused PR checks for changed contracts; repository-wide checks for cross-surface acceptance/mainline. Remote CI replays the selected validation in a clean environment rather than adding a classifier. Aggregate diagnostics are schedule/manual unless their generator/schema changed; deterministic checks stay local unless the remote adds a contract.

## Issue and mirror responsibility

Publish a durable Issue only for recurrent, out-of-scope or later work; not fixed rows, rejected hypotheses or ordinary review questions. Local schema checks and remote GitHub reconciliation are separate; reconcile only on publication/main/manual when state matters.

## Structure planning and visualization

Before substantive drafting, use or complete the ordered outline and evidence. A bounded edit keeping that structure needs no new outline. Reserve a structural-decision record for unsettled ownership, reader routes, source, split/merge or validation topology; ordinary outlines need no packet, graph, skip receipt or new approval.

Use diagrams only when they clarify state, ownership, dependency or flows beyond text/tables; render and read back selected diagrams only. Prose/flow diagnostics address a concrete ambiguity, not a default gate.

## Experiment and object-design responsibility

Experiment evidence covers hypothesis, inputs, method, environment, metrics, outputs and reproducibility. Select OOP review only when stateful ownership, extensibility, mutation or dependency risk matters, not for numerical functions/simple scripts. Lifecycle owns run identity/state; the artifact owner owns role/identity/checksum. Reports/publication are selected consumers, not a second state or fabricated artifact source.

## Report writing and finding closure

Connect claims to evidence, keeping observations, inferences, limits and next actions distinct; no fixed heading count. Close at zero accepted blockers, not zero raw findings. Document deferred scope, advisory findings and demonstrated false positives briefly.

## Test design

A regression test needs a contract, reachable input or reproduced failure and a stable decidable oracle. Existing failing input is evidence. Add mechanism or null-hypothesis detail only for unresolved or complex cases, not as a fixed provenance schema.

## Review, Python readability, and OOP/SOLID

Review findings are classified by severity, reachability, evidence, and resolution. Durable issue routing is independent from whether a row is a valid review finding.

OOP/SOLID review exists when inheritance/substitutability, dependency inversion, responsibility ownership, or a public object model changes. A Python class/dataclass/type annotation alone is not sufficient activation evidence. Python readability findings are blocking only when they expose concrete maintenance or dependency failures such as cycles, duplicated ownership, or public/private ambiguity; helper physical ordering is guidance, not an API/correctness gate.

## PR queue planning and agent topology

Use a queue/DAG only for interacting source→pin, conflict or publication dependencies. Independent PRs need base/head/diff/check/authority. Start with one owner; delegate independent work, competing hypotheses or valuable validation without unmanaged write contention.

## Write controls

Write safeguards are selected from operation properties. Local/reversible writes may proceed without ceremonial two-phase commit. Bounded remote/reconcilable writes require fresh identity, authority, preconditions, and readback appropriate to the API. Irreversible, high-impact, destructive, or shared-mutable writes require stronger controls such as explicit approval, conflict prevention, or single-writer ownership. Do not emulate unsupported transaction phases merely to produce receipts.

## HTML artifact and serving boundary

HTML output owns the artifact and validation needed to ensure the reader can open and interpret it. Starting an HTTP server, binding a port, and publishing a local/external URL are delivery operations and occur only when preview/serve/publication is explicitly requested. Closeout evidence records artifact identity, provenance, and selected validation; optional operations are recorded only when actually performed.

## Routing state

Task routing has one authoritative selected-skill set plus evidence-backed deferred candidates. Historical aliases may be compatibility reads, but new consumers must not treat ACTIVE/DEFERRED/MATCHED/RELATED variants as independent sources of truth. Candidates do not execute until their activation evidence is satisfied.

## Structure repair and review scope

Known owner, drift, expected state, repair and readback imply reconcile, not replan. Plan structure for uncertain or overlapping owners/sources/targets. Review changed subtree, direct readers/reverse edges and responsible boundary; full-tree only for root ownership, broad moves or grounded gap/overlap. Routine edits do not invoke prose-graph without a specific unresolved reader-flow issue.

## Coordination and runtime bundles

Run bundles exist for work that genuinely needs role/write-scope coordination across multiple owners or shared mutable state. Bundle bootstrap is a local explicit operation. A remote workflow that only creates and uploads a bundle does not by itself constitute multi-agent coordination.
