<!--
@dependency-start
contract reference
responsibility Defines the source-to-parent evidence handoff without granting source checkout mutation authority.
upstream design ../../documents/runtime/runtime-log-archive.md owns archive publication.
upstream design ./agent-canon-update-route.md owns source branch and parent readback.
upstream implementation ../../bootstrap.sh owns runtime lifecycle and eval collection.
@dependency-end
-->

# Source publication handoff

Source publishes the reviewed PR and merged `main`; parent reads it back and
runs its own validation. Handoff records qualified Issue/PR, branch, merge
commit/tree, focused/profile checks, external runtime and cleanup readback,
collection and any requested archive publication receipt.

Do not write parent records, vendor paths, gitlinks, source symlinks, projected
or copied policy, or source-local artifacts. Use the
[typed archive route](../runtime/runtime-log-archive.md#publication-sequence);
failure retains spool and receipt.
