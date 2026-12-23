# AgentCanon Update Skill

<!--
@dependency-start
contract workflow
responsibility Owns editing, publishing, and consuming AgentCanon as a standalone source repository.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime design
upstream design ../../documents/runtime/bootstrap-runtime.md user lifecycle contract
upstream implementation ../../bootstrap.sh Host lifecycle entrypoint
upstream design ../../README.md native CLI CI and release procedure
downstream design ../../documents/runtime/runtime-log-archive.md eval archive owner
@dependency-end
-->

## Change route

Work in the AgentCanon development checkout. Use the
[branch rules](../../documents/operations/BRANCH_SCOPE.md) and
[implementation workflow](codex-task-workflow.md). Trace the requested
behavior across source, generated views, installed tools and consumers.
Keep the affected declarations, callers, documentation and tests aligned.

## Source-Free Parent Migration

For an authorized migration, identify AgentCanon-owned gitlinks, configuration,
generated projections and dispatch calls. Remove retired references and retain
the parent's code, tests, environment and unrelated instructions. Update mixed
files at the affected references. Verify the consumer's normal entry points
and review the final diff for remaining dependencies.

## Runtime bootstrap

Use native commands directly; the [installed bootstrap](agent-canon-bootstrap.md#command-shape) distributes the setup and maintains its own archive. Keep analysis read-only and place
runtime artifacts outside source. For writes, honor the tool's authorized
root and paths and confirm the resulting changes.

## Validation and closeout

Verify the changed guarantees in the environment that consumes them.
For skill changes, use [Updating Skills](README.md#updating-skills).
For producer or archive changes, use [eval accumulation](agent-eval-accumulation.md).
Use [PR processing](pr-processing.md) for authorized publication and
integration. Distinguish source integration, release publication and installed
runtime adoption in the reported evidence.
