<!--
@dependency-start
contract reference
responsibility Documents the repository structure contract checker.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/repo_structure_contract.rs compares repo trees with the structure contract
upstream design ../structure/repo-structure-contract.toml defines expected repository structure profiles
downstream implementation ../../tools/catalog.yaml catalogs this checker
@dependency-end
-->

# Repo Structure Contract

Use `agent-canon repo-structure-contract --root .` to observe the tree via `tree -a -J`, or pass an existing observation using `--tree-json <file>`. The [structure contract](../structure/repo-structure-contract.toml), not checker implementation, owns profile selection, required/optional paths, generated-path exclusions and unexpected-path severity.
