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

Use the [installed bootstrap](agent-canon-bootstrap.md#command-shape), intended source and target revisions and a unique run ID.

```bash
"$BOOTSTRAP" "${COMMON[@]}" eval collect --root "$TARGET" --run-id "$RUN_ID"
```

Check family results, required reports and identity. Preserve the external spool and diagnostics; repair and rerun only the affected producer. Use `eval-accumulation-check` for requested whole-archive checks.

For authorized manual publication, run `"$BOOTSTRAP" "${COMMON[@]}" eval sync --run-id "$RUN_ID"`. Check run ID, remote ref, tree and files in the receipt; report collection and publication separately. Leave pending runs to the delivery owner.
