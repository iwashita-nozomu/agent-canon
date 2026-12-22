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

Select the relevant command (project Git, ripgrep, Ruff or BasedPyright). For dependency-manifest evidence only, use [dependency review](../../../../../agents/skills/dependency-analysis.md); do not bundle unrelated checks.
