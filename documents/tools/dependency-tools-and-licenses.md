<!--
@dependency-start
contract reference
responsibility Documents AgentCanon dependency-related tools, external runtime tools, and license evidence.
upstream design README.md tool documentation placement policy
upstream design ../runtime/runtime-profiles-and-check-matrix.md runtime profile and validation routing
upstream design ../../CONTAINER_OPERATIONS.md devcontainer and Docker ownership boundary
upstream design ../../tools/catalog.yaml structured AgentCanon tool catalog
upstream environment ../../agent-canon-environment.toml machine-readable environment and compiled tool contract
upstream implementation ../../tools/runtime/dispatch/agent-canon/Cargo.toml AgentCanon Rust CLI crate license and dependency manifest
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates catalog and docs consistency
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/tool_drift.rs validates tool and documentation trace links
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/convention_compliance.rs validates shared convention wiring
@dependency-end
-->

# Dependency Tools And Licenses

この文書は、AgentCanon が依存関係の解析、環境構築、検証で使う主な
tool を人間向けにまとめます。機械可読の正本は次のままです。

- AgentCanon 内部 tool の正本: `tools/catalog.yaml`
- 外部 toolchain / compiled tool の正本: `agent-canon-environment.toml`
- Docker / devcontainer への配置責務: [CONTAINER_OPERATIONS.md](../../CONTAINER_OPERATIONS.md)

この文書は license advice ではありません。配布、再配布、商用利用、
container image 公開、model weight 共有を行う前に、該当 version の
package metadata、upstream license、distro copyright file、model card を再確認
してください。

## Reader Map

Use this document to answer which dependency-related tools and external runtime
tools AgentCanon summarizes for readers, and where license evidence must be
rechecked. Start with Source Relationship and Verification Policy, then read
Staleness Risk before relying on a snapshot. The remaining sections group
AgentCanon-owned dependency tools, runtime/environment tools, Rust crate
snapshots, boundaries, and upstream license evidence.

## Source Relationship

この図は、文書がどの正本を読者向けの一覧へ射影しているかを示します。
図は license authority を主張せず、source の責務境界だけを表します。

```mermaid
flowchart TD
  catalog["tools/catalog.yaml"] --> doc["dependency-tools-and-licenses.md"]
  env["agent-canon-environment.toml"] --> doc
  container["CONTAINER_OPERATIONS.md"] --> doc
  upstream["Upstream package or model license"] --> doc
  doc --> readme["documents/tools/README.md"]
  doc --> checks["docs check / dependency header checks"]
```

## Verification Policy

- `local` は AgentCanon source tree 内の metadata で確認できる license です。
- `upstream` は 2026-06-11 に upstream project / official package page で確認した
  license です。
- `distro` は Debian / Ubuntu などの package が持つ copyright file を確認する
  必要がある license です。
- `model-card` は software license ではなく、model artifact の card / repository が
  authority です。
- `unresolved` は local source だけでは license を断定しない entry です。

再確認コマンドの例:

```bash
cargo metadata --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml --format-version 1 \
  | jq -r '.packages[] | [.name, .version, (.license // "NOASSERTION")] | @tsv'

dpkg-query -L <debian-package> | rg '/copyright$'
sed -n '1,160p' /usr/share/doc/<debian-package>/copyright
```

## Staleness Risk

License information is a time-bound snapshot, not a permanent fact. Treat this
table as stale and rerun the verification policy when any of these events occur:

- a tool version, install source, default model selector, package manager, or
  container base changes;
- AgentCanon starts distributing a compiled binary, container image, packaged
  archive, or bundled model artifact;
- a PR changes `bootstrap/container/image/Dockerfile`,
  `bootstrap/container/image/dependencies.toml`, or `tools/runtime/dispatch/agent-canon/Cargo.toml`;
- an upstream license, model card, distro package copyright file, or package
  metadata source is unavailable, inconsistent, or moved.

The closeout rule for those changes is: refresh the relevant row in this
document, record the source URL or local metadata path used, and state whether
the license was verified from `local`, `upstream`, `distro`, `model-card`, or
left `unresolved`. Do not claim license compatibility from this document alone.

## AgentCanon-Owned Dependency Tools

この表の tool は AgentCanon repository 内の実装です。license は repository
license の `LICENSE` と、Rust crate については `tools/runtime/dispatch/agent-canon/Cargo.toml`
を根拠にします。

| Tool | Command | Purpose | Writes | License Status |
| --- | --- | --- | --- | --- |
| `run-repo-dependency-review` | `bash tools/analysis/dependencies/run_repo_dependency_review.sh` | dependency manifest の scan、format、graph review をまとめて実行します。 | no | local: Apache-2.0 |
| `scan-dependency-headers` | `bash tools/analysis/dependencies/scan_dependency_headers.sh` | explicitly selected analysis scope の existing manifest annotation coverage を棚卸しします。 | no | local: Apache-2.0 |
| `check-dependency-header-format` | `bash tools/validation/semantic/dependencies/check_dependency_header_format.sh` | selected path の manifest context projection を検証します。 | no | local: Apache-2.0 |
| `check-dependency-headers` | `tools/bin/agent-canon check-dependency-headers` | explicitly selected files の dependency manifest declaration と typed edge/path grammar を検証します。 | no | local: Apache-2.0 |
| `check-dependency-graph` | `bash tools/analysis/dependencies/check_dependency_graph.sh` | dependency manifest graph、self reference、cycle、edit-scope expansion を検証します。 | no | local: Apache-2.0 |
| `scip-index` | `tools/bin/agent-canon scip-index` | Runs a selected native SCIP indexer and projects bounded definitions, references, and implementations. | yes | local: Apache-2.0 |
| `render-dependency-manifest-graph` | `tools/bin/agent-canon render-dependency-manifest-graph` | canonical dependency query から TSV / Graph IR / Markdown / DOT / HTML projection を生成します。 | yes | local: Apache-2.0 |

## AgentCanon Runtime And Environment Tools

この表は shared devcontainer や AgentCanon local tooling が利用する外部 tool を
まとめます。`agent-canon-environment.toml`、image-owned fixed capabilities、
`.devcontainer/dependencies.toml` に現れる tool を中心にしています。

| Tool | Purpose | AgentCanon Surface | License Status |
| --- | --- | --- | --- |
| `agent-canon` Rust CLI | docs check、semantic index、structured analysis などの統一 CLI。 | `tools/runtime/dispatch/agent-canon/Cargo.toml`, `tools/bin/agent-canon` | local: Apache-2.0 |
| `markdownlint-cli2` 0.17.2 | Markdown style rules called by the AgentCanon docs check. | `bootstrap/container/image/dependencies.toml`, `.markdownlint-cli2.jsonc` | upstream: MIT |
| Rust toolchain: `rustup`, `cargo`, `rustc`, `rust-src`, `rust-analyzer` | AgentCanon Rust CLI の build と language-server support。 | `bootstrap/container/image/dependencies.toml` | upstream: Apache-2.0 OR MIT for official Rust projects; verify component repository |
| `clangd-18` (Ubuntu 24.04 Noble package) | C/C++ language-server analysis in the shared runtime。 | `bootstrap/container/image/dependencies.toml` (`clangd-language-server`) | upstream: Apache-2.0 WITH LLVM-exception; package metadata: <https://packages.ubuntu.com/noble/clangd-18> |
| `scip` 0.10.0 | Official SCIP stats, lint, and print/readback CLI for standard index.scip artifacts. | `bootstrap/container/image/dependencies.toml` (`scip-cli`) | upstream: [Apache-2.0](https://github.com/scip-code/scip/blob/v0.10.0/LICENSE) |
| `@sourcegraph/scip-python` 0.6.6 | Native Python SCIP indexer; requires a project-owned Python environment input. | `bootstrap/container/image/dependencies.toml` (`scip-python`) | upstream: [MIT](https://github.com/sourcegraph/scip-python/blob/scip/LICENSE.txt) |
| `scip-clang` 0.4.0 | Native C/C++ SCIP indexer for explicit JSON compile databases on Linux x86_64. | `bootstrap/container/image/dependencies.toml` (`scip-clang`) | upstream: [Apache-2.0](https://github.com/sourcegraph/scip-clang/blob/v0.4.0/LICENSE) |
| `rtk` 1.3.0 | Codex が実行する Git・テストなどのコマンド出力を圧縮する CLI。 | `bootstrap/container/image/dependencies.toml` (`rtk`) | upstream: [Apache-2.0 と BUSL-1.1](https://github.com/rtk-ai/rtk#editions-and-licence) |
| `jq` | JSON / JSONL の compact extraction と CI evidence 整形。 | `agent-canon-environment.toml`, `.devcontainer/dependencies.toml` | upstream: MIT for `jq`; docs are CC BY 3.0 |
| `experiment-runner-admitted` | ExperimentRunnerのmerged provider。admitted request/result、UUID visibility、child lifecycleを提供します。 | `agent-canon-environment.toml`, `documents/experiments/gpu-admission-r5-ordered-integration-interface.json` | consumer-provided runtime; AgentCanon does not install or import it |
| Open Ontologies 2.1.0 | Explicitly selected RDF/OWL claim preservation and read-only ontology preview; source revision and Cargo lock are fixed, with Lean 4.33.1 checkers built separately. | `agent-canon-environment.toml` (`external_provider.open_ontologies`), `documents/tools/formal_proof.md` | upstream: [MIT at pinned source revision](https://github.com/fabio-rovai/open-ontologies/blob/2ecb50c2ca7e99778d767251ec8ca64146c1669f/LICENSE); engine and checker binary digests are recorded per run |
| Node.js 22.23.3 + npm | manifest-selected npm tools, Quarto-associated Mermaid validation, and Puppeteer runtime. | NodeSource `node` record in `bootstrap/container/image/dependencies.toml`; `/usr/local` remains the typed npm-global prefix | upstream: MIT for Node.js core; Artistic-2.0 for bundled npm; review package notices |
| GnuPG 2.4.4 | Verifies the signed NodeSource apt-repository key during image dependency installation. | `bootstrap/container/image/dependencies.toml` (`gnupg`, dependency of `node`) | upstream: GPL-3.0-or-later |
| Quarto 1.10.19 | Standard document HTML renderer and embedded Pandoc provider. | `bootstrap/container/image/dependencies.toml` (`quarto`) | upstream: MIT for Quarto; review bundled component notices |
| vl-convert 1.9.0 | Official Vega-Lite CLI for static SVG/PNG conversion in the shared tool runtime. | `bootstrap/container/image/dependencies.toml` (`vl-convert`) | upstream: BSD-3-Clause |
| Lychee 0.24.2 | Offline local-link and fragment validation. | `bootstrap/container/image/dependencies.toml` (`lychee`), `tools/validation/documentation/config/lychee.toml` | upstream: Apache-2.0 OR MIT |
| `@mermaid-js/mermaid-cli` 12.0.0 | Mermaid diagram validation in the shared docs route. | `bootstrap/container/image/dependencies.toml` (`mermaid-cli`) | upstream: MIT |
| Puppeteer 25.13.0 + Chrome Headless Shell | Image-owned multiarch headless browser launched by Mermaid CLI; regular Chrome download is skipped. | `bootstrap/container/image/dependencies.toml` (`puppeteer`), `PUPPETEER_CACHE_DIR` and `PUPPETEER_CHROME_SKIP_DOWNLOAD` in `bootstrap/container/image/Dockerfile` | upstream: Apache-2.0 for Puppeteer; verify Chrome for Testing notices |
| Puppeteer archive extraction | `unzip` extracts the image-owned Chrome Headless Shell archive during Puppeteer's standard postinstall. | `bootstrap/container/image/dependencies.toml` (`puppeteer-unzip`) | Ubuntu archive package notices |
| Chrome for Testing runtime libraries | Shared amd64/arm64 system libraries required by Puppeteer's image-owned browser. | `bootstrap/container/image/dependencies.toml` (`puppeteer-*` Ubuntu 24.04 package records) | Ubuntu archive package notices |
| `npm` CLI | `@openai/codex` の install に使う JavaScript package manager。 | `.devcontainer/dependencies.toml` | upstream: Artistic-2.0 |
| Codex CLI: `@openai/codex` | local Codex runtime entrypoint。 | `.devcontainer/dependencies.toml` | upstream: Apache-2.0 |
| GitHub CLI: `gh` | GitHub のリポジトリ、Issue、PR の操作。 | `.devcontainer/dependencies.toml` | upstream: MIT |
| `gitleaks` | secret scanning。 | `.devcontainer/dependencies.toml`, `tools/validation/ci/checks/scan_secrets.sh` | upstream: MIT |
| `trufflehog` | secret discovery / verification。 | `.devcontainer/dependencies.toml`, `tools/validation/ci/checks/scan_secrets.sh` | upstream: AGPL-3.0 |
| `detect-secrets` | current tree / baseline 型の secret scanning。 | `.devcontainer/dependencies.toml`, `tools/validation/ci/checks/scan_secrets.sh` | upstream: Apache-2.0 |
| `git` | source checkout、submodule、branch / PR workflow。 | `.devcontainer/post-create.sh`, update tools | upstream: GPL-2.0 |
| `cmake` | native tool build。 | `.devcontainer/post-create.sh` | upstream: BSD-3-Clause |
| `curl` | installer、release asset、license source fetch。 | `.devcontainer/post-create.sh` | upstream: curl license |
| `python3.12`, `pipx`, `python3-packaging`, `python3-yaml` | Runtime Python helper execution and manifest-defined isolated tool installs。`pipx` command/package is a build-only provider and is purged; generated `check-jsonschema` / `yamllint` launchers and their venvs remain runtime assets。 | `bootstrap/container/image/Dockerfile`, `bootstrap/container/image/dependencies.toml` | Python: Python Software Foundation License; pipx: MIT; Packaging: Apache-2.0 OR BSD-2-Clause; distro package licenses vary |
| `tar`, `xz-utils`, `ca-certificates`, `build-essential`, `pkg-config` | archive extraction, fixed image capability, native build support。 | `.devcontainer/Dockerfile`, `.devcontainer/dependencies.toml` | distro: verify package copyright files |
| `texlive-latex-base` (pdfLaTeX) | pdfLaTeX document rendering。 | `.devcontainer/dependencies.toml` (`pdflatex`) | TeX Live: mixed free software; verify distro copyright files |
| `latexmk` | Academic-writing PDF build orchestration。 | `.devcontainer/dependencies.toml` | upstream: GPL-2.0 |
| `texlive-latex-recommended`, `texlive-latex-extra` | LaTeX packages used by academic-writing documents。 | `.devcontainer/dependencies.toml` | TeX Live: mixed free software; verify distro copyright files |
| `texlive-fonts-recommended`, `texlive-pictures` | Fonts, TikZ, and picture support。 | `.devcontainer/dependencies.toml` | TeX Live: mixed free software; verify distro copyright files |
| `texlive-xetex` (XeLaTeX) | XeLaTeX document rendering。 | `.devcontainer/dependencies.toml` (`xelatex`) | TeX Live: mixed free software; verify distro copyright files |
| `texlive-extra-utils` (pdfcrop) | PDF cropping for generated figures。 | `.devcontainer/dependencies.toml` (`pdfcrop`) | TeX Live: mixed free software; verify distro copyright files |
| `dvisvgm` | DVI / EPS / PDF to SVG conversion for document assets。 | `.devcontainer/dependencies.toml` | upstream: GPL-3.0-or-later |
| `ghostscript` | PDF / PostScript processing support。 | `.devcontainer/dependencies.toml` | upstream: AGPL or commercial license |
| `poppler-utils` | PDF inspection / conversion helper tools。 | `.devcontainer/dependencies.toml` (`poppler`) | distro: mixed GPL / LGPL / MIT package metadata; verify exact package |

## Rust Crate Dependency Snapshot

The AgentCanon Rust CLI declared its own license as Apache-2.0 in
`tools/runtime/dispatch/agent-canon/Cargo.toml`. On 2026-06-18, `cargo metadata` for
`tools/runtime/dispatch/agent-canon/Cargo.toml` reported these license families in direct and
transitive crates:

- Apache-2.0
- MIT
- MIT OR Apache-2.0 / MIT/Apache-2.0
- (Apache-2.0 OR MIT) AND BSD-3-Clause
- BSD-2-Clause OR Apache-2.0 OR MIT
- Unlicense OR MIT
- Zlib
- Unicode-3.0, through `unicode-ident`

The direct Rust CLI dependency `yaml-rust2` was added for catalog-backed YAML
routing metadata parsing and reports `MIT OR Apache-2.0` in `cargo metadata`.

The exact crate set is lockfile- and registry-dependent. Regenerate the snapshot
with the command in [Verification Policy](#verification-policy) before publishing
a binary distribution or container image.

## Boundary

- This document may summarize license evidence, but it does not replace
  upstream license files or distro package metadata.
- `tools/catalog.yaml` remains the structured catalog for AgentCanon-owned
  tools. Do not copy every catalog entry into this page.
- `agent-canon-environment.toml` remains the machine-readable source for shared
  toolchain and compiled-tool expectations.
- Project-specific dependencies belong in the derived repository's own
  `docker/README.md`, package manifest, or environment documentation.

## Upstream License Evidence Checked

- Rust license policy: <https://www.rust-lang.org/policies/licenses/>
- rustfmt license: <https://github.com/rust-lang/rustfmt>
- rust-analyzer license: <https://github.com/rust-lang/rust-analyzer>
- Ubuntu 24.04 package metadata for the current image contract: <https://packages.ubuntu.com/noble/clangd-18>
- LLVM license: <https://llvm.org/LICENSE.txt>
- jq license: <https://github.com/jqlang/jq>
- Node.js license: <https://github.com/nodejs/node/blob/main/LICENSE>
- npm CLI package metadata: <https://github.com/npm/cli/blob/latest/package.json>
- Codex CLI license: <https://github.com/openai/codex>
- GitHub CLI license: <https://github.com/cli/cli>
- gitleaks license: <https://github.com/gitleaks/gitleaks/blob/master/LICENSE>
- TruffleHog license: <https://github.com/trufflesecurity/trufflehog/blob/main/LICENSE>
- detect-secrets license: <https://github.com/Yelp/detect-secrets/blob/master/LICENSE>
- Git license: <https://git-scm.com/about>
- CMake license: <https://cmake.org/licensing/>
- curl license: <https://curl.se/docs/copyright.html>
- Python license: <https://docs.python.org/3/license.html>
- TeX Live copying policy: <https://www.tug.org/texlive/copying.html>
- latexmk package page: <https://ctan.org/tex-archive/support/latexmk>
- dvisvgm package page: <https://ctan.org/pkg/dvisvgm/>
- Ghostscript licensing: <https://ghostscript.com/licensing>
- Poppler license and source: <https://poppler.freedesktop.org/>
