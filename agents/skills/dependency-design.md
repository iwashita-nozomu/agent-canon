<!--
@dependency-start
contract skill
responsibility Places dependencies under the canonical Dockerfile-image-test structure.
upstream design ../../CONTAINER_OPERATIONS.md container ownership boundary
upstream design ./environment-maintenance.md expected environment structure owner
downstream implementation environment-maintenance.md consumes the dependency placement decision
@dependency-end
-->

## Decision Route

Trace the commands that consume each dependency. Put standard build and
runtime dependencies in their Dockerfile target and optional tools in the
image selected by the relevant workflow. Keep credentials, data, models,
devices and host drivers external.

Use the project-owned standard package manifests and build stages. Retain required pins and official artifact verification.
Remove repeated installation from consumers such as CI, Compose and
post-create hooks. Pass the placement decision to
[environment maintenance](environment-maintenance.md).
