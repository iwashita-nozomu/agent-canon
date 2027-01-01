# Responsibility Scope Management

<!--
@dependency-start
contract reference
responsibility Documents the canonical total single-owner relation for tracked paths in each repository.
upstream design ../structure/repo-structure-contract.toml separate path existence and kind contract
upstream design ../../responsibility-scope.toml machine-readable repo-local ownership manifest
downstream design ../../templates/documents/responsibility-scope.template.toml starter manifest for template-derived repositories
upstream design ../../tools/catalog.yaml structured tool ownership
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/responsibility_scope.rs validates total single ownership
@dependency-end
-->

Each repository defines ownership in its own top-level
[`responsibility-scope.toml`](../../responsibility-scope.toml).
The [starter](../../templates/documents/responsibility-scope.template.toml) illustrates the format.

## Ownership relation

A tracked path belongs to the single scope whose `paths` match after applying `exclude_paths`.
The manifest identifies the owner and class. Its `protecting_tools` refer to the
[tool catalog](../../tools/catalog.yaml). Issue references include the target repository.
[Structure](../structure/repo-structure-contract.toml) defines which files must exist.

## Lookup

```bash
agent-canon responsibility-scope --root . --path README.md --format json
```

Each entry in `path_owners` lists the matching scope IDs.
An empty list shows an ownership gap. Multiple IDs show overlap.
