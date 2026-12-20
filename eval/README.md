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

評価結果は明示された runtime spool へ。Source tree に保存しません。
`eval sync` は [archive contract](../documents/runtime/runtime-log-archive.md) に従い
[agent-canon-log](https://github.com/iwashita-nozomu/agent-canon-log) に追記し、
remote ref/tree/blob を照合。未公開・失敗分は spool に残します。Spool や report は
fixture の代わりではありません。
