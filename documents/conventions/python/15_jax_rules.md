<!--
@dependency-start
contract policy
responsibility Documents JAX/Equinox の運用規約 for this repository.
@dependency-end
-->

# JAX/Equinox の運用規約

この章は、JAX/Equinox 実装時の運用ルールをまとめます。

## 規約

- 動的反復は `jax.lax.while_loop`（`done`/residual/breakdown があれば `maxiter` 固定でも動的）。意味上固定回は `fori_loop`、各 state を返す固定回は `scan`。Python if/for や JIT 内 bool/int/float 変換に依存せず、設定 scalar は入口で `jnp.asarray(..., dtype=...)` にします。
- debug は `DEBUG` と `jax.debug.print`。carry は次状態、停止判定、出力のために必要な値だけ。未使用値、再計算可能値、診断専用値は外します。

## 再現性のための禁止事項

- GPU/IREE lowering の `while_loop` で反復本体の reduction/compare 由来 bool を `cond` へ返しません。初期短絡は `active_maxiter`、反復中は数値 sentinel と state freeze で表します。同型・同 shape の選択を返すだけの `lax.cond` は配列上の selection にし、while+case を増やしません。
- GPU tracing/実験は import 前に `XLA_PYTHON_CLIENT_PREALLOCATE=false`。CUDA 初期化失敗は観測と `gpu_validation_blocker=<reason>` を記録し、JAX/XLA/IREE lowering、solver、optimizer、convergence、residual、benchmark/実験を CPU で代替しません。
- LLVM backend witness を要求する JIT root は、計算に使う動的 tensor leaf を持たせます。全 static/constant では IREE が dispatch を生成せず、VM の成功だけでは LLVM `.ll` の根拠になりません。
