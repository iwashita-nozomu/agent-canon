<!--
@dependency-start
contract reference
responsibility Routes prompt and skill observations to empirical evaluation.
upstream design ../../agents/canonical/skills.md defines skill registry.
upstream design ../../agents/canonical/CODEX_SUBAGENTS.md defines subagent routing.
upstream design ../../.codex/personal/skills/code-visualization/SKILL.md defines the runtime route under evaluation.
upstream design ../../agents/skills/code-visualization.md defines the canonical route contract under evaluation.
downstream implementation ../../eval/definitions/issue_eval_manifest.toml registers issue-derived eval cases.
downstream implementation ../../.github/ISSUE_TEMPLATE/eval-capture.yml captures new eval candidates.
downstream implementation ../../.github/PULL_REQUEST_TEMPLATE.md requires eval evidence.
@dependency-end
-->

# Evaluating prompt and skill changes

[Compare observed behavior](../../agents/skills/empirical-prompt-tuning.md#workflow) when the change calls for it. A valid alternative that produces the requested outcome is useful evidence.

The [case index](../../eval/definitions/issue_eval_manifest.toml) preserves the source Issue, protected behavior and links to evidence. Version 2 drops the prescriptive route lists. The [original rubrics](https://github.com/iwashita-nozomu/agent-canon/blob/c8b9450a76d517ff630fcd73f3c90b5188a93543/eval/definitions/issue_eval_manifest.toml) describe earlier workflows. Use the [Eval form](../../.github/ISSUE_TEMPLATE/eval-capture.yml) for a new observation.
