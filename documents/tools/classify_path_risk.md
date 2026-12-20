<!--
@dependency-start
contract reference
responsibility Documents path-risk classifier usage.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/classify_path_risk.rs classifies changed paths into runtime profiles.
upstream design ../runtime/runtime-profiles-and-check-matrix.md defines profile-based validation routing.
downstream implementation ../../tests/agent_tools/test_classify_path_risk.py tests representative profiles.
@dependency-end
-->

# classify_path_risk.rs

Use this tool to turn a changed-path list into an active runtime profile and
targeted validation route.

```bash
git diff --name-only origin/main...HEAD > "${AGENT_CANON_RUNTIME_ROOT:?}/changed-paths.txt"
tools/bin/agent-canon classify-path-risk \
  --paths-file "${AGENT_CANON_RUNTIME_ROOT:?}/changed-paths.txt" \
  --format text
```

The classifier is a direct native CLI/test-owned surface. It does not require a
separate manual workflow wrapper.

The classifier provides optional guidance. [CI](../../.github/workflows/agent-canon-static-gates.yml)
handles Markdown formatting independently.
