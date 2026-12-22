<!--
@dependency-start
contract reference
responsibility Documents the explicit source-to-consumer root instruction composition route.
upstream design ../design/entrypoint-owner-map.md consumer root composition contract
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/entrypoint_composer.rs deterministic composer
downstream design ../../ROOT_AGENTS.md common consumer base
@dependency-end
-->

# Consumer root instruction composer

Maintainers invoke `compose-consumer-entrypoint --base <ROOT_AGENTS.md> --specific <consumer-text> --output <AGENTS.md>`. Set `--source-root` when outside the AgentCanon checkout. The regular root file is source-free; its [atomic publication and rejection rules](../design/entrypoint-owner-map.md#consumer-root-composition) are canonical. Do not target nested entries or use a vendor, submodule, updater or runtime projection.
