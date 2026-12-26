<!--
@dependency-start
contract agent-runtime
responsibility Documents the retired Eval path and points to canonical owners.
upstream design ../../eval/README.md source and result boundary
upstream design ../../eval/definitions/README.md manifest and producer routes
upstream design ../../documents/operations/issue-label-taxonomy.md defines eval labels and routing.
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs resolves explicit manifest inputs
downstream implementation ../../templates/documents/github/issue/eval-capture.yml captures eval issues.
@dependency-end
-->

# Legacy Eval Manifest Path

The canonical source and route index are [eval/](../../eval/README.md) and
[eval/definitions/](../../eval/definitions/README.md). Keep this directory
empty except for this compatibility note.

The runtime no longer forwards old manifest arguments. Replace the
`agents/evals/` prefix with `eval/definitions/` in saved commands.

Do not add manifests or generated results here. Old `agents/evals/results/`
data is a migration input; new results belong in the external runtime spool and
archive described by the [archive contract](../../documents/runtime/runtime-log-archive.md).

For new issue-derived cases, use the [Eval issue form](../../.github/ISSUE_TEMPLATE/eval-capture.yml),
its [canonical template](../../templates/documents/github/issue/eval-capture.yml), and the
[prompt and skill evaluation checklist](../../documents/codex/prompt-skill-evaluation-checklist.md).
