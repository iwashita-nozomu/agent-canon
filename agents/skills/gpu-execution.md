# gpu-execution

<!--
@dependency-start
contract skill
responsibility Runs the configured GPU command before route diagnosis; keeps admission and managed lifecycle opt-in.
upstream design ../../documents/experiments/gpu-direct-command.md optional admission adapter contract
upstream design experiment-lifecycle.md optional managed experiment artifact boundary
downstream design ./environment-maintenance.md consumes the ordinary GPU execution route
downstream design ../../tools/README.md project execution guidance
downstream implementation ../../.codex/personal/skills/gpu-execution/SKILL.md Codex discovery shim
@dependency-end
-->

## 通常の実行

既存の規定 entrypoint を GPU・image・mount・資源設定のまま先に実行します。事前の環境探索・承認・予約・receipt・wrapper は不要です。成功後に GPU を選び直さず、非JAXの処理にJAX/XLAを設定しません。

下記は native Docker が規定経路で、単一 `GPU`、`IMAGE`、コマンドと引数が既知の場合だけの例です。

```bash
docker run --rm --gpus "device=$GPU" "$IMAGE" "$@"
```

## 空き確認と失敗の扱い

実際の終了コード・出力から調べ、GPU可視性・使用状況が疑わしいときだけ daemon 側の `nvidia-smi` を確認します。アプリの assertion、表示プロセス、別名前空間の PID 不明だけで GPU 不良や通常実行の禁止を判断しません。空きは観測時点の情報で予約ではありません。不明なら明記し、他者の処理を停止・横取りしません。無断で `--gpus all`、別daemon、driver変更へ逃がさず、資源上限、権限、再実行禁止の指示を守ります。

## 必要な場合だけ使う経路

明示された排他予約だけ [admission](../../documents/experiments/gpu-direct-command.md)、管理対象の topic・case・snapshot・artifact だけ [experiment-lifecycle](experiment-lifecycle.md) を使います。通常の pytest、benchmark、診断には不要です。

## 検証と報告

指定GPU、コマンド、終了コード、必要な出力を記録します。実機GPU使用は実際のbackendで確認し、JAXだけコンテナ内の `jax.default_backend() == "gpu"` を確認します。CPU・疑似実行を実機の証拠にせず、未実行も明記します。index/UUIDは [Docker公式](https://docs.docker.com/engine/containers/gpu/) を参照します。
