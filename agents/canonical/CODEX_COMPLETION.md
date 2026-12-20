# Codex Completion

<!--
@dependency-start
contract agent-runtime
responsibility Owns completion evidence, validation, and delegation to the selected closeout owner.
upstream design ./CODEX_WORKFLOW.md conditional task-phase reader map
upstream design ../../documents/design/entrypoint-owner-map.md document responsibility split
upstream design ../task_catalog.yaml bounded and coordination execution routes
upstream design ../skills/change-review.md evidence-driven review and recheck
@dependency-end
-->

## Reader Map

Use [delivery guidance](ROOT_DELIVERY.md) for the operation the user requested.

## 6. Validation

Work backward from the requested result. Reuse evidence for unchanged inputs.
Verify changes through the actual entry point, finished artifact or derivation.
For AgentCanon CI, use the [build and formatting scope](../internal-routines/static-check.md).

If a result is wrong or still unverified, [investigate the cause](../skills/dependency-analysis.md#method)
and [resume the original operation](CODEX_IMPLEMENTATION.md#return-from-a-repair-detour).
Keep running work under observation when the request requires its result.

## Completion Readiness

Match the integrated result, including delegated work, to every requested
outcome. Confirm publication at its destination when authorized.
[Report](ROOT_DELIVERY.md#result-reporting) what changed, why and what the
evidence establishes. For a genuine blocker, identify the affected outcome,
attempted alternatives and remaining requirement. On completion, wait for
the user's next instruction.
