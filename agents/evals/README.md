<!--
@dependency-start
contract agent-runtime
responsibility Documents legacy Eval path compatibility and points to canonical owners.
upstream design ../../eval/README.md source and result boundary
upstream design ../../eval/definitions/README.md manifest and producer routes
upstream design ../../documents/operations/issue-label-taxonomy.md defines eval labels and routing.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_manifest_paths.rs resolves legacy manifest paths
downstream implementation ../../templates/documents/github/issue/eval-capture.yml captures eval issues.
@dependency-end
-->

# Legacy Eval Manifest Path

The canonical source and route index are [eval/](../../eval/README.md) and
[eval/definitions/](../../eval/definitions/README.md). Keep this directory
empty except for this compatibility note.

The native [manifest path resolver](../../tools/runtime/dispatch/agent-canon/src/eval_manifest_paths.rs)
treats paths rooted at `agents/evals/`, except `agents/evals/results/`, as
legacy manifest inputs. It warns and forwards the remaining path under
`eval/definitions/`. An absolute path is forwarded only when it is inside the
supplied repository root and has that same legacy shape. Paths under
`agents/evals/results/` and absolute paths outside the root are not forwarded.

Do not add manifests or generated results here. Old `agents/evals/results/`
data is a migration input; new results belong in the external runtime spool and
archive described by the [archive contract](../../documents/runtime/runtime-log-archive.md).

For new issue-derived cases, use the [Eval issue form](../../.github/ISSUE_TEMPLATE/eval-capture.yml),
its [canonical template](../../templates/documents/github/issue/eval-capture.yml), and the
[prompt and skill evaluation checklist](../../documents/codex/prompt-skill-evaluation-checklist.md).
