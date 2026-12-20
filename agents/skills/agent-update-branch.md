# Agent Update Branch Skill
<!--
@dependency-start
contract skill
responsibility Documents Agent Update Branch Skill for this repository.
upstream design ../canonical/CODEX_WORKFLOW.md provides branch and closeout policy
upstream design ../../documents/operations/BRANCH_SCOPE.md commit/push authority and local-only state
upstream design ./agent-canon-update.md owns standalone AgentCanon source PRs
@dependency-end
-->

## Branch Reuse

Resume compatible work using [standard Git checkouts](repository-topic-clone.md).
Select the destination by the material being updated.

- Keep private prompt feedback and knowledge in the private archive. Send
  generated results through [eval accumulation](agent-eval-accumulation.md).
- Change shared skills, tools and evaluation definitions in the
  [AgentCanon source checkout](agent-canon-update.md). Adopt published changes
  through the consumer's [dependency workflow](dependency-module-change.md).
- Use [integration](integration.md) for local merges and
  [pr-processing](pr-processing.md) for authorized publication.
