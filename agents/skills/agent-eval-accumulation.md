# agent-eval-accumulation

<!--
@dependency-start
contract skill
responsibility Documents accumulated AgentCanon eval evidence repair and validation.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../eval/definitions/README.md accumulated eval family contract
upstream design ../../documents/runtime/runtime-log-archive.md external log archive boundary
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation.rs runs registered eval producers
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/eval_accumulation_check.rs validates accumulated eval families
downstream implementation ../../.codex/personal/skills/agent-eval-accumulation/SKILL.md exposes this workflow as a runtime skill
@dependency-end
-->

## Required Flow

Run the selected native evaluator directly, with an external runtime directory.

```bash
agent-canon evaluate-codex-agent-roles --root "$SOURCE" \
  --runtime-root "$RUNTIME_ROOT" --run-id "$RUN_ID" --accumulate
```

Check the result and original diagnostics; rerun only a failed producer.
Use `eval-accumulation-check` for a requested whole-archive assessment.
For a selected main Eval, dispatch the existing Actions workflow explicitly; the
archive owner verifies and publishes them. For a previously collected
versioned bundle, use the archive owner's `archive-eval` with its explicit
source, spool and run ID, after authorization. Preserve pending data on failure.
