# result-artifact-writeout
<!--
@dependency-start
contract skill
responsibility Owns durable file identity, semantic role, content checksum, no-overwrite behavior, and readback for result artifacts that actually exist.
upstream design ../canonical/skills.md skill canon registry
upstream design ../canonical/ARTIFACT_PLACEMENT.md run-local and durable artifact placement
upstream design retention.md explicit experiment-artifact retention disposition and preservation conditions
upstream design ../../documents/experiments/experiment-report-style.md experiment report artifact policy
upstream design prose-reasoning-graph.md claim support and source-based reasoning review
downstream implementation ../../.codex/personal/skills/result-artifact-writeout/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Ownership Contract

採用した保存方針に従い、原出力・状態・版を一緒に保存し、要約や別形式はそこから作ります。一意なパスか追記のみを使い、報告前に要求内容を読み戻します。

## Destination Rules

- For agent reports, use `reports/agents/<run-id>/`. Archive one report via
  `runtime-log-archive-git archive-agent-report --report-dir reports/agents/<run-id>`
  and the authorized publisher. The archive owns snapshot manifests and indexes.
- Use [eval accumulation](agent-eval-accumulation.md) for evals and the
  [runtime archive](../../documents/runtime/runtime-log-archive.md) for hooks.
  Preserve failure and partial results for diagnosis.
- For experiments use the runner's output paths and [retention policy](retention.md).
  Keep raw data in the configured external archive. Verify identity and contents
  before releasing the local copy.

Use [report writing](report-writing.md) for interpretation and
[HTML output](html-output.md) for requested HTML.
