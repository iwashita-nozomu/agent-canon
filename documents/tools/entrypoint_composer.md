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

The maintainer's `compose-consumer-entrypoint --base <ROOT_AGENTS.md> --specific <consumer-text> --output <AGENTS.md>` writes exact input bytes, separators and SHA-256 digests with current AgentCanon commit provenance. Set `--source-root` when outside that checkout. The resulting regular root file needs no AgentCanon checkout or runtime.

Create atomically or refresh only a valid managed file. Unmarked/partial files, directories and symlinks fail unchanged. Nested entries and `AGENT.md` are out of scope. The composer uses fixed argv and named inputs, not consumer modules, a Python adapter, vendor/submodule/links, updater or resident projection.
