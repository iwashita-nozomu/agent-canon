# environment-maintenance
<!--
@dependency-start
contract skill
responsibility Owns the expected Dockerfile-to-image-to-test structure for repository environments.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
upstream design ./gpu-execution.md ordinary GPU Docker execution and optional admission boundary
downstream implementation ./dependency-design.md dependency placement under the expected structure
downstream implementation ./environment-cleanup.md environment cleanup route
downstream implementation ./devcontainer-exec.md targeted running-container execution boundary
@dependency-end
-->

## Method

Trace affected commands from project configuration through build targets,
runtime wiring and CI. Reuse the owning [dependency declaration](dependency-design.md)
and keep consumer settings consistent. Use the project's runner for its
tests and [shared bootstrap](agent-canon-bootstrap.md) for AgentCanon tools.

Verify through the normal task command. Reuse its result for the capabilities
exercised. Use a targeted probe to distinguish causes of a failure or to
establish a required property outside that path. Distinguish configuration,
build and runtime evidence. Resume the original operation after repair.

Use [environment cleanup](environment-cleanup.md) when retiring old dependencies
or replacing a runtime.
