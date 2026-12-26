# environment-maintenance
<!--
@dependency-start
contract skill
responsibility Maintains and retires project dependencies and runtime resources across builds and CI.
upstream design ../canonical/skills.md skill canon registry
upstream design ../../CONTAINER_OPERATIONS.md canonical container and devcontainer ownership boundary
upstream design ./agent-canon-bootstrap.md host tool distribution
downstream design ./experiment-review.md experiment runtime evidence
@dependency-end
-->

## Method

Trace each command from its project runner through manifests, build targets
and CI. Declare dependencies once in the package manifest or image stage
that supplies them. Preserve required pins and upstream verification.
Keep credentials, models, data, devices and host drivers external.
Use [installed AgentCanon tools](agent-canon-bootstrap.md#command-shape) directly.

Verify through the normal task command. Reuse its result for the capabilities
exercised. Use a targeted probe to distinguish causes of a failure or to
establish a required property outside that path. Distinguish configuration,
build and runtime evidence. Resume the original operation after repair.

## Dev Container

For an explicitly selected Dev Container, use the project's workspace, user
and shell. Diagnose identity or directory errors with the same selector.
Report the selected configuration, command, outcome and supplied task reference.

```bash
devcontainer exec --workspace-folder <project-root> [--config <selector>] \
  zsh -lc '<project-command>'
```

## GPU

Run the project's Make, Compose or scheduler command directly. It owns device
selection, reservations and limits. Stay within the assigned devices and
preserve other jobs. Establish actual GPU use from run evidence.

## Retiring resources

Trace installers and runtime resources to active consumers by ID and path.
Move needed state and dependencies, switch consumers and verify the replacement.
Protect user data, pending logs, shared resources and recovery generations.
For authorized cleanup, recheck references and remove only the identified idle
resources, including failed candidates owned by the task. Confirm by ID and path.
