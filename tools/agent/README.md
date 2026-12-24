<!--
@dependency-start
contract tool
responsibility Defines internal AgentCanon tool placement areas.
upstream design ../catalog.yaml structured tool audience and placement catalog
upstream design ../README.md shared tool family ownership and migration policy
downstream implementation ../runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates effective tool audience and placement
@dependency-end
-->

# Internal Tool Areas

Internal Skill support belongs in [Skill helpers](skills/README.md); orchestration and template rendering are native. [The catalog](../catalog.yaml) owns public identity, audience, placement and actual runtime/compatibility paths. A helper directory or migration placeholder is not a public entrypoint.
