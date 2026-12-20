# result-artifact-writeout
<!--
@dependency-start
contract skill
responsibility Owns durable file identity, semantic role, content checksum, no-overwrite behavior, and readback for result artifacts that actually exist.
upstream design ../canonical/skills.md skill canon registry
upstream design ../canonical/ARTIFACT_PLACEMENT.md run-local and durable artifact placement
upstream design retention.md explicit experiment-artifact retention disposition and preservation conditions
upstream design ../../documents/experiments/experiment-report-style.md experiment report artifact policy
upstream design prose-reasoning-graph.md prose graph output artifact contract
downstream implementation ../../.codex/personal/skills/result-artifact-writeout/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Ownership Contract

Use the producing tool's result and the selected storage policy. Keep the raw
output, status and source revision together. Derive summaries and alternate
formats from that output. Use unique paths or append-only records. Read back
saved files and confirm the requested content before reporting their paths.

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
