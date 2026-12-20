# Internal Agent Routines

<!--
@dependency-start
contract agent-runtime
responsibility Documents internal agent routines that are workflow-routed but are not public Codex skills.
upstream design ../skills/catalog.yaml enumerates public skill families
upstream design ../skills/README.md defines the public skill surface contract
downstream design ../canonical/CODEX_WORKFLOW.md routes internal review routines through workflow stages
downstream design chatgpt-codex-routing.md owns request modality before Codex workflow admission
downstream design incremental-code-change.md connects dependency-ordered migration and final validation
downstream design verification-result-structuring.md structures verification findings and completion reports
@dependency-end
-->

担当の workflow・ロールが選んだ手順を参照します。公開スキルとの区別と shim の配置は
[Skills](../skills/README.md) が正本です。

## Routine Groups

| Group | Files | Public Route |
| ----- | ----- | ------------ |
| Design and implementation | [design-implementation-correspondence.md](design-implementation-correspondence.md) | selected design-to-diff review |
| Verification and completion reports | [verification-result-structuring.md](verification-result-structuring.md) | Report observed results and their evidence |
| Request modality routing | [chatgpt-codex-routing.md](chatgpt-codex-routing.md) | root entrypoints before `$agent-orchestration` |
| GitHub-connected work | [github-connected-work.md](github-connected-work.md) | `$pr-processing` when current-session GitHub transport is available |
| Incremental code change | [incremental-code-change.md](incremental-code-change.md) | `$code-cleanup` for dependency-ordered changes, retirement review, and final validation |
| Review routines | [critical-review.md](critical-review.md), [project-review.md](project-review.md), [report-review.md](report-review.md), [comprehensive-review.md](comprehensive-review.md) | [responsibility-cleanup](../skills/responsibility-cleanup.md), research workflow validation, and the selected project review |
| Academic review routines | [citation-evidence-review.md](citation-evidence-review.md), [logic-gap-review.md](logic-gap-review.md), [notation-definition-review.md](notation-definition-review.md) | `$academic-writing`, `$paper-writing`, `$prose-reasoning-graph` |
| Docs review routines | [docs-completeness-review.md](docs-completeness-review.md), [docs-consistency-review.md](docs-consistency-review.md) | [long-form-writing](../skills/long-form-writing.md) and the selected document review |
| Research routines | [experiment-change-loop.md](experiment-change-loop.md), [research-perspective-review.md](research-perspective-review.md) | `$experiment-lifecycle`, `$adaptive-improvement-loop`, `$research-workflow` |
| Validation and project health | [static-check.md](static-check.md), [project-health.md](project-health.md) | selected validation profiles and [project-review](project-review.md) |
| GitHub status | [github-status-lifecycle.md](github-status-lifecycle.md) | [pr-processing](../skills/pr-processing.md) when Issue status reconciliation is requested |
| Subagent startup routines | [subagent-startup.md](subagent-startup.md) | `$subagent-bootstrap`, `agent-canon route --area agents` |

公開スキルに昇格するときは [Skill Canon](../canonical/skills.md) に従い、カタログ・shim と
ランタイム検証を同じ変更で更新します。
