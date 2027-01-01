<!--
@dependency-start
contract reference
responsibility Defines AgentCanon runtime profiles and risk-based validation routing.
upstream design ../../ROOT_AGENTS.md root runtime entrypoint and closeout model
upstream design ./SHARED_RUNTIME_SURFACES.md shared runtime surface ownership policy
downstream design ../../agents/canonical/CODEX_WORKFLOW.md Codex execution workflow
downstream design ../agent-canon/agent-canon-update-route.md update scope
downstream implementation ../../tools/validation/ci/runners/run_all_checks.sh repo check runner
downstream implementation ../../tools/catalog.yaml structured tool catalog
@dependency-end
-->

# Runtime Profiles And Check Matrix

## Check Matrix

| Change | Check |
| --- | --- |
| AgentCanon Markdown, including skills | [Markdown formatting](../design/formatting.md#markdown-execution) |
| AgentCanon tools | Build the tools and load their entry points |
| A consuming project | Use the project's own validation for the affected behavior |

Choose further checks from the [requested outcome](../../agents/canonical/CODEX_COMPLETION.md#6-validation).
For example, a delivery claim depends on the [published result](runtime-log-archive.md#publication-sequence).

## Validation Failure Response

[Locate the cause](../../agents/skills/dependency-analysis.md#method) in the affected operation.
Keep the original guarantee when repairing a check. When a responsibility moves,
[retire the obsolete path](../../agents/skills/refactor-loop.md#移行と確認) and its dedicated fixtures.
