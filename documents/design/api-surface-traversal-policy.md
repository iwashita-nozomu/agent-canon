<!--
@dependency-start
contract policy
responsibility Defines public API traversal evidence and its repair-versus-preservation boundary.
upstream design ../../ROOT_AGENTS.md necessary API changes and consumer migration
upstream design ../../agents/skills/dependency-analysis.md requires cause and evidence before fixes.
upstream design ../conventions/coding-conventions-python.md defines helper and API-use discipline.
downstream implementation ../../eval/definitions/issue_eval_manifest.toml registers the API-surface eval case.
downstream design ../../agents/canonical/ROOT_IMPLEMENTATION.md applies traversal to necessary API changes
@dependency-end
-->

# API Surface Traversal Before Negative Conclusions

Fix the [agreed target](../conventions/software-engineering-principles.md#sep-01-contract-first) and use the [minimal evidence scope](../conventions/software-engineering-principles.md#sep-06-kiss). Before ruling out an API, check public imports/exports, signatures, constructor fields, nested configuration/factories, and examples/tests. Record the exact missing selector/method/field/extension and affected owner. Reading public surfaces grants no vendor patch, public API change or wrapper authority.

## After traversal: repair and migration

Prefer direct use, configuration and composition. Implement only the evidenced gap, but repair or replace a defective or needless public surface when necessary for the agreed behavior, instead of freezing an old signature or adding an adapter only to preserve it. Preserve required semantics, explicit compatibility, access and authority; update affected callers/tests/docs and remove superseded paths under the [API change boundary](../../agents/canonical/ROOT_IMPLEMENTATION.md#public-api-additions). No unrelated API expansion, new approval stage or unchanged-consumer audit.
