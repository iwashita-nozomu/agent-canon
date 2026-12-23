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

Use the [installed bootstrap](agent-canon-bootstrap.md#command-shape),
the intended source and target revisions, and a unique run ID. Only this selected legacy archive operation needs the archive runtime; explicitly start and register its read-only target if not already available.

```bash
"$BOOTSTRAP" "${COMMON[@]}" eval collect --run-id "$RUN_ID"
```

Check family results, required reports and source identity against the
collection. Keep the external spool and original diagnostics for failed or
corrupt outputs. Resolve the cause and rerun the affected producer.
Use `eval-accumulation-check` for a requested whole-archive assessment of current reports. Historical imports are not current evidence.

For authorized manual publication, run
`"$BOOTSTRAP" "${COMMON[@]}" eval sync --run-id "$RUN_ID"`.
Confirm the run identity, remote ref, tree and files in the publisher receipt.
Report collection and publication separately. Preserve pending runs for
the existing delivery service.
