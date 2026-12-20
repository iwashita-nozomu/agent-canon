# Native CPython provider

The optional Rust executable uses safe PyO3 for CPython attachment/lifetimes; the native AgentCanon CLI builds/starts without Python. The [shared image](../../../bootstrap/container/image/Dockerfile) installs it, or use `PYO3_PYTHON` and `cargo install --locked --path tools/runtime/python-provider`; select via PATH or `AGENT_CANON_PYTHON_PROVIDER`.

`runtime` and `pdf-extract` output one JSON result; the latter uses installed `pypdf` on stdin. `proof-trace-alignment` executes the selected existing trace through `runpy`, uses CPython AST, and delegates contracts/tokens/expressions/path counts to Rust. Exceptions produce `fail`/exit 1; bad CLI arguments exit 2. The caller owns environment and file authority. Retire former Python routes only after callers and independent checks move; JAX retains its existing owner until then.
