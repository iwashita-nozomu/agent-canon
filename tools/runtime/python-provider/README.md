# Native CPython provider

This Rust executable connects AgentCanon's external parser and trace operations
to CPython. The standalone AgentCanon CLI keeps its own build and
startup independent of Python. PyO3 owns interpreter attachment and Python
object lifetimes; the provider uses its safe API and forbids local unsafe code.

Build in the existing tool or consumer execution environment with
`PYO3_PYTHON` selecting its interpreter:

```sh
cargo build --locked --manifest-path tools/runtime/python-provider/Cargo.toml
```

The [shared image build](../../../bootstrap/container/image/Dockerfile) installs
the executable. Direct callers can install the crate with
`cargo install --locked --path tools/runtime/python-provider` and
place `agent-canon-python-provider` on `PATH`, or set
`AGENT_CANON_PYTHON_PROVIDER` to its executable path. Python's normal runtime
environment supplies optional packages such as `pypdf`.

The `runtime` and `pdf-extract` commands write one JSON result.
`pdf-extract` reads PDF bytes from stdin.
The native `check-proof-trace-alignment` command selects the provider's
`proof-trace-alignment` operation. That operation loads the existing trace
mapping and uses CPython's standard AST APIs while Rust checks the contracts,
source tokens, expression patterns, and branch/return counts. It emits the
existing text or JSON report and exit code.
Provider exceptions return status `fail` and exit code 1; invalid CLI arguments
return exit code 2. The PDF operation calls the installed `pypdf`. Trace loading
executes the selected existing module through `runpy`.

The opt-in `oat-diagnose` operation reads one validated request JSON from stdin,
imports the clean, pinned `deeplearning-wisc/OAT` checkout, and loads the proxy
model from a local Hugging Face snapshot. It calls upstream hidden-state
extraction, PCA, model-selection training, calibration, and scoring APIs; it
does not download or install the model or dependencies. The selected Python
environment must already include the upstream OAT requirements, including
PyTorch, TorchCDE, TorchDiffEq, Transformers, scikit-learn, and NumPy. Only
AgentCanon's Rust request and response adapters are in this crate; the OAT
implementation remains third-party source at revision
`7aeefc14c7eacb53560b154fbf7e7ac112e980d2` under its upstream MIT license.
The provider also runs a calibrated train-success centroid L2 comparator on the
same PCA representation; the caller-side native adapter supplies the visible
tool-status baseline. Neither baseline uses a minimum-detection fallback.

The caller owns its provider environment and input/output filesystem authority.
Retire an old Python owner after its consumer and independent validation move to
this native route. JAX extraction retains its current owner until that move is
complete.
