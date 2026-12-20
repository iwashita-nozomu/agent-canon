# environment-cleanup
<!--
@dependency-start
contract skill
responsibility Removes alternate environment construction and superseded environments through existing owners.
upstream design ./README.md shared public skill canon
upstream design ../../documents/design/responsibility-cleanup.md responsibility-unit cleanup contract
upstream design ./dependency-design.md dependency placement owner
upstream design ./environment-maintenance.md expected environment structure owner
upstream design ./responsibility-cleanup.md responsibility-unit dispatch owner
downstream implementation ../../.codex/personal/skills/environment-cleanup/SKILL.md runtime discovery shim
downstream implementation ./catalog.yaml public skill registry
downstream implementation ./skill-dependencies.yaml public skill dependency DAG
downstream implementation ../../.codex/config.toml host skill configuration
@dependency-end
-->

## Route

Trace each obsolete installer, image or environment to its owner and active
consumers. Move required dependencies into the [selected image](dependency-design.md)
and update consumers through [environment maintenance](environment-maintenance.md).
Verify normal operation through the project entry point.

## Rebuild cleanup
AgentCanon keeps the previous image until the replacement succeeds, then
releases it. Rebuild older versions from the corresponding Git revision.

Before replacement, identify the existing and candidate resources by ID and
path. Preserve pending logs, user data, shared resources and the generations
required by the installed recovery policy. Transfer needed state and switch
consumers before removing dedicated resources.

For authorized removal, recheck ownership and active references, then remove
only the selected containers, images, volumes, networks, links and registrations.
Include failed candidate resources owned by this task. Confirm removal by ID
and path, and report any remaining resource and cause.
