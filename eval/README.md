<!--
@dependency-start
contract data
responsibility Documents the AgentCanon eval source and external result boundary.
upstream design ../README.md shared canon overview
upstream design ../responsibility-scope.toml eval responsibility scope map
downstream design definitions/README.md eval manifest and producer routes
downstream design ../documents/runtime/runtime-log-archive.md external archive contract
@dependency-end
-->

# Eval

`eval/` owns tracked AgentCanon evaluation manifests and static fixtures.
Producer and checker implementations live in the native tool source under
[`tools/runtime/dispatch/agent-canon/src/`](../tools/runtime/dispatch/agent-canon/src/);
their tests live under [`tests/agent_tools/`](../tests/agent_tools/). Generated
reports and runtime logs do not belong here.

- [definitions/README.md](definitions/README.md) indexes each manifest and its
  current producer or capture route.
- [fixtures/](fixtures/) contains static inputs for those routes.

## Source and results boundary

Measurements, reports, packets, logs, dashboards, and other generated results
are written under an explicit bootstrap runtime spool, such as
`<install-root>/.runtime/spool/<run-id>/`. `eval sync` sends retained evidence
through the host archive adapter to the separate
[`iwashita-nozomu/agent-canon-log`](https://github.com/iwashita-nozomu/agent-canon-log)
repository at `<install-root-parent>/agent-canon-log/`, outside the AgentCanon
source tree. The adapter appends evidence and verifies the remote ref, tree,
and blob before recording publication. Pending or failed publication stays in
the runtime spool; it does not fall back to this source directory.

Runtime-spool copies are transient producer output, not an alternate oracle.
See [the archive contract](../documents/runtime/runtime-log-archive.md) for
retention, retry, and readback behavior.
