# AgentCanon Bootstrap
<!--
@dependency-start
contract skill
responsibility Owns the host-controlled lifecycle of the shared AgentCanon tool runtime.
upstream design ../../documents/design/agent-canon-bootstrap-tool-runtime.md shared runtime, target, and archive boundary
upstream implementation ../../bootstrap.sh sole host bootstrap entrypoint
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs typed control-plane implementation
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_dispatch.rs namespaced tool dispatch and parity boundary
downstream design ./agent-eval-accumulation.md eval evidence collection and archive handoff
downstream implementation ../../tools/runtime/dispatch/agent-canon/tests/bootstrap_runtime_native.rs lifecycle contract tests
downstream implementation ../../tests/tools/test_bootstrap_container_contract.py image and dispatch contract tests
@dependency-end
-->

## User Flow

[host entrypoint](../canonical/CLI_ENTRYPOINTS.md#host-entrypoint) で install・control・target root を分け、現在の resident を使います。project test は project runner、稼働中の image ID と参照は `host-state/active-image.tsv`。

## Command Shape

```bash
INSTALL_ROOT=<absolute-installed-agent-canon-root>
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
ROOT=<authorized-parent-workspace>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$ROOT")
"$BOOTSTRAP" "${COMMON[@]}" tool run --root <project-root> <catalog-id> -- <args...>
```

Use `exec --root <project-root> -- <command>` for a command in the resident.
Targets are read-only. Return tool output to the authorized writer on the
host. Keep runtime output in the control root's `.runtime`.

## Boundary

導入・登録・復旧は [bootstrap 運用](../../documents/runtime/bootstrap-runtime.md)。同じ root の `status` または target 登録から原因を確認し、元のコマンド結果を読み戻します。後片付けは task 所有物だけ。

Codex hook の read-only 登録は既存の信頼範囲内。`codex launch` はホストで Codex を起動します。[Eval](agent-eval-accumulation.md#required-flow)は image 側の producer とホストの認証済みアーカイブ経路を使います。
