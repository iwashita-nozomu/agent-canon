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

Generated results go to an explicit external spool, such as
`<install-root>/.runtime/spool/<run-id>/`, not the source tree or alternate fixtures.
The [archive owner](../documents/runtime/runtime-log-archive.md) appends retained evidence to
[agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log) at
`<install-root-parent>/agent-canon-log/` and verifies the remote ref, tree, and blob.
Pending or failed publication stays in the spool.
