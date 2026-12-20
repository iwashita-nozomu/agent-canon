# comprehensive-development
<!--
@dependency-start
contract skill
responsibility Documents comprehensive-development for this repository.
upstream design ../canonical/skills.md skill canon registry
upstream design ../task_catalog.yaml workflow family and role candidate owner
upstream design ../agents_config.json permanent team role ownership and write policy owner
upstream design ../canonical/CODEX_SUBAGENTS.md Codex subagent inventory and activation contract
upstream design ../internal-routines/design-implementation-correspondence.md cross-surface design-to-implementation correspondence route
upstream design ../../documents/conventions/software-engineering-principles.md contract-first decision precedence and responsibility-boundary policy
upstream design ../../documents/conventions/common/03_comments.md material decision-comment policy
upstream design ../../documents/design/semantic-responsibility-contract.md semantic action and verification-owner allocation
upstream design ../../documents/design/entrypoint-owner-map.md root entrypoint responsibility migration boundary
@dependency-end
-->

## Cross-surface work

Trace the whole request from public behavior through shared mechanisms,
consumers, failures and validation. Identify dependencies before dividing work.
Use [task execution](codex-task-workflow.md) for each complete responsibility,
including migration and retirement.

Sequence dependent changes. Use [delegation](subagent-bootstrap.md) for
independent work whose result can be integrated and checked. Review both the
individual guarantees and their interaction through the public entry points.
