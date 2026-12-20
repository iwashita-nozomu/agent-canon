# grilling
<!--
@dependency-start
contract skill
responsibility Provides an explicit, read-only design-tree interview that resolves the user's decisions before implementation.
upstream design ../../documents/design/request-intent-and-update-relation.md owns question scope, explicit write clauses, and handoff separation
upstream design ./agent-orchestration.md owns fact discovery and the existing post-interview handoff route
upstream implementation ./catalog.yaml owns public skill identity and explicit trigger metadata
upstream implementation ./skill-dependencies.yaml owns the public-skill dependency relation
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/skill_materialization.rs generates the runtime discovery shim
@dependency-end
-->

## Use When

Use this read-only interview when the user explicitly asks to stress-test a
plan or decision. Inspect the available evidence first.

## Interview Contract

Map the decisions and their dependencies. Ask the currently answerable
questions together, each with relevant facts, the effect of the choice and a
recommendation. Wait for the answers before asking dependent questions.
Revise the plan as assumptions change. Finish with the agreed decisions and
their rationale. Implementation requires its own authorization.

## Upstream Attribution

Adapted from Matt Pocock's `grilling` skill in `mattpocock/skills`:

- source: <https://github.com/mattpocock/skills/blob/6654f6b60cd9d5be8b54c6fafe44346dabeb3b76/skills/productivity/grilling/SKILL.md>
- source snapshot: `6654f6b60cd9d5be8b54c6fafe44346dabeb3b76`
- license: MIT; the required copyright and permission notice is recorded in
  [`references/agent-canon-technology-bibliography.md`](../../references/agent-canon-technology-bibliography.md)

Only the AgentCanon routing, read-only authority, and existing handoff boundary
are local adaptation. The upstream design-tree, dependency-frontier,
whole-frontier-round, recommendation, fact-finding, user-decision, and
frontier-empty semantics remain the behavioral source.
