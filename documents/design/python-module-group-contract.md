# Python Module-Group Contract

<!--
@dependency-start
contract design
responsibility Defines parent-owned Python module group declarations and validation.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/python_module_groups.rs validates the contract
@dependency-end
-->

The parent owns `documents/design/python-module-groups.toml`; AgentCanon owns its validation. Each `[[module_group]]` has stable `id`, readable `label`, optional `role`, and `submodules` (production paths like `python/jax_util/base`). Use cohesive design groups, not one generated group per file.

## Contract Validation

Native `python-module-groups-check` rejects a missing contract, absent/stale production members or duplicate ownership. It discovers under `python/`, excluding tests, stubs, egg-info, caches and other non-production. A valid coverage result does not decide semantics; the parent changes the group boundary.
