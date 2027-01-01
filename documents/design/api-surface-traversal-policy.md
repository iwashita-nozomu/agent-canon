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

Trace the requested behavior from its caller through the public API, including the configuration the caller actually uses. A gap is the part of the [required behavior](../conventions/software-engineering-principles.md#sep-01-contract-first) that this route cannot provide.

## After traversal: repair and migration

Reuse or compose the existing operations. When the API itself needs a change, [migrate its consumers](../../agents/canonical/ROOT_IMPLEMENTATION.md#public-api-additions) and retire the old path within the agreed compatibility boundary.
