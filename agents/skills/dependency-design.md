<!--
@dependency-start
contract skill
responsibility Places dependencies under the canonical Dockerfile-image-test structure.
upstream design ../../CONTAINER_OPERATIONS.md container ownership boundary
upstream design ./environment-maintenance.md expected environment structure owner
downstream implementation environment-maintenance.md consumes the dependency placement decision
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/environment_dependencies.rs native typed build-input manifest validator and installer
downstream implementation ../../tools/validation/dependencies/docker_dependency_validator.sh validates dependency placement
@dependency-end
-->

## Decision Route

Trace the commands that consume each dependency. Put standard build and
runtime dependencies in their Dockerfile target and optional tools in the
image selected by the relevant workflow. Keep credentials, data, models,
devices and host drivers external.

Use the existing manifest for providers, versions and build stages.
Remove repeated installation from consumers such as CI, Compose and
post-create hooks. Pass the placement decision to
[environment maintenance](environment-maintenance.md).

## Tool Commands

Use the applicable manifest command or the normal build and test path.

```bash
./tools/bin/agent-canon environment-dependencies validate --workspace . --manifest bootstrap/container/image/dependencies.toml --format text
./tools/bin/agent-canon environment-dependencies dry-run --workspace . --manifest bootstrap/container/image/dependencies.toml --format json
docker build -f <Dockerfile> --target <canonical-target> -t <image> .
docker run --rm <runtime-wiring> <image> <canonical-full-test-command>
```
