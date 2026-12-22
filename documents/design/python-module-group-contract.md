# Python Module-Group Contract

<!--
@dependency-start
contract design
responsibility Defines parent-owned Python module group declarations.
@dependency-end
-->

Module-group definitions are parent-repository design state. AgentCanon owns the
policy; the parent repository owns the concrete group list.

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

## Contract Review

When a production module is added, moved, or removed, compare the parent
repository's changed package paths with the registry. Match each production
submodule to one group and remove obsolete entries. Test, stub, cache, and
build directories are outside the registry. The parent repository owns the
review and any project-specific checks.
