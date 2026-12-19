# Python Module-Group Contract

<!--
@dependency-start
contract design
responsibility Defines parent-owned Python module group declarations and validation.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/python_module_groups.rs validates the contract
@dependency-end
-->

Module-group definitions are parent-repository design state. AgentCanon owns the
policy and validation tool; the parent repository owns the concrete group list.

The default parent-repo contract path is:

```text
documents/design/python-module-groups.toml
```

Each `[[module_group]]` entry declares a stable group `id`, a human label, an
optional role description, and the Python submodules covered by that group:

```toml
[[module_group]]
id = "jax_util_base"
label = "jax_util Base"
role = "Core protocols, operators, logging, and scalar/vector type surface."
submodules = ["python/jax_util/base"]
```

The contract is intentionally small. A repository should use design-level groups
that humans and agents can reason about, usually on the order of tens of groups,
not a generated group for every file.

## Contract Validation

`python-module-groups-check` validates that the parent-repo contract exists and
that the contract submodule list matches the production Python package
submodules discovered under `python/`.

The checker excludes tests, type stubs, egg-info directories, cache directories,
and other non-production surfaces. It reports:

- missing contract file;
- production Python submodules missing from the contract;
- contract submodules that no longer exist;
- duplicate submodule ownership.

The checker does not decide group semantics. If a group boundary is wrong, the
parent repo updates `documents/design/python-module-groups.toml`.
