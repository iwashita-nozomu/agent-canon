<!--
@dependency-start
contract reference
responsibility Documents Git diff summary and dependency-header evidence.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/git_dependency_diff_summary.rs summarizes Git diffs.
upstream implementation ../../tools/analysis/dependencies/run_repo_dependency_review.sh expands dependency-header graph evidence.
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/git_dependency_diff_summary_native.rs tests CLI behavior.
@dependency-end
-->

# git-dependency-diff-summary

Use this command only when the Git diff needs dependency-header expansion.
For Git-only inspection, use `git diff --name-status` and `git diff --stat` directly.

```bash
agent-canon git-dependency-diff-summary \
  --root . --base origin/main --head HEAD \
  --runtime-root /external/runtime \
  --format markdown
```

The selected runtime receives changed paths, Git stats, dependency-header
evidence, `summary.md` and `summary.json` (schema
`agent_canon.git_dependency_diff_summary.v3`). Use `--skip-dependency-review`
to omit header expansion, or `--strict-dependency-review` to require manifests.
[External symbol evidence](scip_index.md) stays separate from this report.
