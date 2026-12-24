<!--
@dependency-start
contract reference
responsibility Defines parent readback after an AgentCanon source merge.
upstream design ./agent-canon-update-route.md standalone source update route
upstream design ../../documents/runtime/bootstrap-runtime.md explicit runtime lifecycle
@dependency-end
-->

# Parent AgentCanon readback checklist

Read back the merged AgentCanon main commit and tree for the qualified
`iwashita-nozomu/agent-canon#<number>`.
Use [source publication handoff](source-publication-parent-handoff.md) and verify
with the parent-owned Docker/test runner. Keep source-free: no vendor/submodule,
projection, source link or copied policy. Use the explicit Bootstrap root only
if tools are needed; keep source, runtime, project-test and archive evidence
separate outside the source checkout. Project-owned resources are cleaned up
by the project owner using their exact identities after readback.
