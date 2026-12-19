<!--
@dependency-start
contract reference
responsibility Routes optional symbol evidence to the project's upstream indexer and viewer.
upstream design ../design/dependency-manifest-design.md distinguishes declared dependencies from symbol evidence.
@dependency-end
-->

# External symbol and reference evidence

Use the project’s supported editor language server or code-index viewer directly.
Install the tool through the project environment and follow its build and
environment configuration; for example,
[clangd](https://clangd.llvm.org/installation) can read a compile database.
If the project uses the SCIP format, use its upstream language indexer
and the [SCIP CLI](https://github.com/scip-code/scip) directly.
The shared image already provisions SCIP, scip-clang and scip-python for
supported targets. See the installed commands' `--help` for their options.
Keep generated indexes out of Git.

Check that the index covers the relevant source and commit. A reference is
not necessarily a call, and an unavailable, stale or partial index cannot
establish that no reference exists. These tools do not reproduce the retired
AgentCanon report or its JSON schema.
