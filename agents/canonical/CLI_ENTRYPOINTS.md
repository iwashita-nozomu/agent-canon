# AgentCanon CLI Entrypoints

<!--
@dependency-start
contract reference
responsibility Defines the sole Host entrypoint and typed command routes for the standalone AgentCanon runtime.
upstream implementation ../../bootstrap.sh owns Host lifecycle admission
upstream design ../../documents/runtime/bootstrap-runtime.md owns runtime, target, eval, and cleanup semantics
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/bootstrap_runtime.rs implements the command family
downstream design ./CODEX_WORKFLOW.md consumes task and closeout routes
@dependency-end
-->

## Host entrypoint

リリース側は PATH の `agent-canon`、共有ツールは明示した install・control・target root の `bootstrap.sh` を使います。AgentCanon のソース、build、test はその runtime の current-source binary。リリースの更新はソース・スキル同期と別です。

```bash
INSTALL_ROOT=/absolute/path/to/agent-canon
BOOTSTRAP="$INSTALL_ROOT/bootstrap.sh"
CONTROL=<authorized-control-root>
TARGET=<selected-source-or-project-root>
COMMON=(--repository-root "$INSTALL_ROOT" --control-parent-root "$CONTROL")

"$BOOTSTRAP" "${COMMON[@]}" install
"$BOOTSTRAP" "${COMMON[@]}" start
"$BOOTSTRAP" "${COMMON[@]}" target add --root "$TARGET" --mode read-only
```

各呼び出しで control root を渡します。既定の状態はその ignored `.runtime/` に保管し、host lifecycle に別の runtime root override はありません。周辺ディレクトリの探索で target を決めません。

## Tool commands

Use a catalog ID for a typed public tool command:

```bash
"$BOOTSTRAP" "${COMMON[@]}" tool run --root "$TARGET" route -- --list
```

Use the explicit argv-only route for a caller-selected command. The command
runs inside the resident tool container with the target as its working
directory:

```bash
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph build --root . --profile default --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph status --root . --profile default --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph query --root . --profile default --all --format json
"$BOOTSTRAP" "${COMMON[@]}" exec --root "$TARGET" -- \
  agent-canon graph context --root . --profile default --path README.md --format json
```

No route accepts a shell command string. Python tools use their image path or
a catalog ID; they do not gain flat global executable names.

## Task and Codex routes

Task admission and release are explicit:

```bash
"$BOOTSTRAP" "${COMMON[@]}" task admit --task-id <task-id> --root "$TARGET"
"$BOOTSTRAP" "${COMMON[@]}" task release --task-id <task-id> --outcome completed
```

`install` and `update` create one explicit control-root directory link for
skills, per-file role links, and the personal `~/.codex/config.toml` source.
They preserve foreign entries and do not link project hooks or
authentication/session/cache state. `codex launch` prepares and exports the
isolated Codex home, then sets `CODEX_HOME` only for the launched child.

```bash
"$BOOTSTRAP" "${COMMON[@]}" codex launch --project-root "$TARGET"
```

Use `codex prepare` separately only when preparing the isolated home without
starting Codex.

## Evaluation and archive

```bash
"$BOOTSTRAP" "${COMMON[@]}" eval collect --root "$TARGET" --run-id <run-id>
```

Collection runs the registered producers inside the tool image. Use the
[Eval publication route](../skills/agent-eval-accumulation.md) only when archive
publication is selected. It completes after remote ref/tree/blob readback.

## Closeout

通常タスクの完了で共有環境を停止・削除しません。必要時に `status` で確認し、許可された [停止・GC・アンインストールと復旧](../../CONTAINER_OPERATIONS.md#cleanup-and-recovery) を使います。`docker system prune` は使いません。プロジェクトのビルド・テスト・GPU・依存はプロジェクトが所有します。
