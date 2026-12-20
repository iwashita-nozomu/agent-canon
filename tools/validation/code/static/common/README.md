# Common Static Analysis
<!--
@dependency-start
contract tool
responsibility Documents cross-language static analysis entrypoints.
upstream design ../README.md language-organized static analysis index
upstream design ../../../../../documents/design/dependency-manifest-design.md dependency manifest policy
upstream implementation ../../config/ruff-magic-values.toml configures native Python magic-value checks
upstream implementation ../../../../analysis/dependencies/run_repo_dependency_review.sh reviews explicitly selected dependency annotations
@dependency-end
-->

Common static-analysis entrypoints cover repo surfaces regardless of implementation language.

Select one check for the finding. Use the project's installed Git, ripgrep,
Ruff, or BasedPyright directly. Use the [dependency review](../../../../../agents/skills/dependency-analysis.md)
only for dependency-manifest evidence. Do not dispatch a bundle of unrelated checks.
