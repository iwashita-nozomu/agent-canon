<!--
@dependency-start
contract tool
responsibility Defines the target area for skill-owned AgentCanon helper tools.
upstream design ../../catalog.yaml structured tool audience and placement catalog
upstream design ../README.md internal tool placement policy
upstream design ../../../agents/skills/agent-orchestration.md point-of-use Skill reading policy
downstream implementation ../../runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates skill-helper placement
@dependency-end
-->

# Skill Helpers

Use this directory for helpers whose primary caller is a skill packet rather
than a repository user. A helper may be listed in `tools/catalog.yaml` with
`audience: skill` and `placement: skill_helper` before its file is physically
moved here.

Use native Skill discovery. For additional owner material, read the authorized
Markdown section directly using [Owner-First Read Trace](../../../agents/skills/agent-orchestration.md#owner-first-read-trace).
