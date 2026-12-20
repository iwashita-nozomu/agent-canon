# AgentCanon Tool Guide

<!--
@dependency-start
contract reference
responsibility Routes readers to standalone AgentCanon tools without recreating Host or parent-repository execution paths.
upstream design ../runtime/bootstrap-runtime.md shared tool runtime and Host adapter boundary
upstream implementation ../../bootstrap.sh sole Host lifecycle entrypoint
upstream implementation ../../tools/catalog.yaml machine-readable tool inventory
downstream implementation ../../tools/runtime/dispatch/agent-canon/src/catalog/tool_catalog.rs validates catalog documentation
downstream design ../../agents/canonical/CLI_ENTRYPOINTS.md typed command examples
@dependency-end
-->

## Execution boundary

AgentCanon tools run in the shared non-root tool container created by
`bootstrap.sh`. The AgentCanon source and selected project targets are mounted
read-only unless an exact mutation capability is registered. Python/Rust
caches, logs, reports, receipts, Cargo targets, and temporary files remain in
the explicit external runtime root.

Project builds, tests, GPU execution, and application dependencies remain in
the project-owned execution environment. The tool container does not execute
project commands.

## Public command routes

- Compare committed source with `git diff --stat BASE HEAD -- src`. For a compressed snapshot size, use `git archive --format=tar REV -- src | gzip -n -6 | wc -c` with identical paths and tools for both revisions. This is archive size, not a code-quality score or the historical v2 measurement.
- `bootstrap.sh ... tool run --root <target> <catalog-id> -- <args...>` runs a
  typed catalog entry through the authenticated runtime.
- `bootstrap.sh ... exec --root <target> -- <argv...>` runs an explicit argv
  command selected by the caller.
- `bootstrap.sh ... eval collect` and `eval sync` own evaluation collection and
  publication to `agent-canon-log`.
- `bootstrap.sh ... codex prepare|launch` owns the isolated runtime-local Codex
  home.

There is no `tools/agent-canon` alias, vendor checkout, source projection,
global Python executable, or Host Cargo fallback.

## Tool families

| Family | Canonical owner |
| --- | --- |
| typed dispatch and route selection | `tools/runtime/dispatch/agent-canon/src/tool_dispatch.rs`, `tools/catalog.yaml` |
| search and source/dependency analysis | Git, source graph, GraphClient, and semantic index |
| runtime artifact and bootstrap boundaries | Rust `runtime_paths.rs`, `runtime_boundary.rs`, `bootstrap_runtime.rs` |
| eval and archive | [Eval commands and evidence](../../eval/definitions/README.md), native `runtime-log-archive-git` and `codex-runtime-summary` |
| docs and structure | Rust `agent-canon docs`, `repo-structure-contract` |
| Skill loading | `bootstrap.sh ... tool run --root <registered-project> skill-document-reader -- ...` via the persistent AgentCanon tool container (bounded UTF-8 chunks) |
| review and completion | native Codex collaboration, selected review Skills, Git and delivery readback |

Each tool that writes requires an external runtime/output root or an explicit
target mutation capability. Read-only tools must not create a source-local
fallback when that capability is absent.

## Guides by task

Use the matching guide below when its owning task applies. This is a reader
index, not a list of tools to run or a second public-tool registry.
[tool-docs.toml](tool-docs.toml) owns tool-to-document mappings and surface
classification; [the tool catalog](../../tools/catalog.yaml) and the existing
execution owner determine the available command route. A link here does not
promote an internal tool, require a check, or revalidate a historical record.

| Reader task | Guides |
| --- | --- |
| Select a task route or inspect the CLI | [Task routing](route.md), [AgentCanon CLI and docs formatting](agent-canon.md) |
| Export bounded Codex runtime summaries | [Codex runtime summary export](codex_runtime_summary.md), [Runtime Log Archive](../runtime/runtime-log-archive.md) |
| Diagnose selected agent trace steps | [Runtime Log Archive](../runtime/runtime-log-archive.md) |
| Search and inspect source | [Repository search](search-coordination.md) |
| Plan dependency or repository changes | [SCIP code impact](scip_index.md), [Dependency changes](../rule/dependency-module-changes.md), [Standard Git checkouts](../rule/repository-topic-clone.md) |
| Inspect repository structure and design evidence | [Repository structure](repo_structure_contract.md), [Path-risk classification](classify_path_risk.md), [Semantic responsibility contracts](semantic_responsibility.md) |
| Review object contracts | [Python readability](oop/python/readability.md), [C++ readability](oop/cpp/readability.md) |
| Read or visualize documents | [Local DOCX reading](#read-docx-locally), [Dependency graph rendering](render_dependency_manifest_graph.md) |
| Plan and check formal proofs | [Formal proof](formal_proof.md), [Lean capabilities](lean_capability_matrix.md), [Lean proof environment](lean_proof_env.md), [Tool proof coverage](tool_proof_coverage.md) |
| Trace source and intermediate representations into proofs | [C++ source IR](cpp_source_canonical_ir.md), [C++ templates to Lean](cpp_template_to_lean.md), [Operational IR to Lean](operational_ir_to_lean.md), [Proof trace alignment](check_proof_trace_alignment.md) |
| Publish changes and share artifacts | [GitHub publication](../../agents/internal-routines/github-connected-work.md), [Wiki publication](../../agents/skills/wiki-publication.md), [HTML artifact access](html_artifact_access.md) |
| Maintain the native CLI release workflow | [Native CLI release workflow](../../tools/README.md#native-cli-release-workflow) |
| Compose or export consumer instructions | [Entrypoint composition](entrypoint_composer.md), [Static seed export](export_static_seed.md) |
| Maintain tool dependencies and imports | [Dependency and license inventory](dependency-tools-and-licenses.md), [Repository-local imports](repo-local-tool-imports.md) |

Keep guide additions, moves, and removals connected through the existing
[reference maintenance rule](../rule/directory-structure.md#参照と到達性).

## Skill reader output

`skill-document-reader` の本文取得は `chunk`、見出し一覧は `index` を使います。
長い本文は `chunk` の `next_offset` から続きを取得します。

## Validation

Validate the selected owner rather than every tool family:

```bash
tools/bin/agent-canon tool-catalog
agent-canon check-convention-compliance
tools/bin/agent-canon docs check-bootstrap --root .
```

Container behavior is validated with `bootstrap.sh install -> target
add -> tool/eval -> stop -> uninstall` and exact resource absence readback.
Do not use `docker system prune`.

## Read DOCX locally

Open the authorized local original in Word or LibreOffice to inspect layout and
editable equations. For a text-only reading copy, use installed Pandoc locally;
write to stdout or an explicitly selected private destination:

```bash
pandoc --from=docx --to=gfm --wrap=none ./document.docx
```

Markdown is a text projection, not a verified bundle. Refer to the original for
layout, figures and math. This route does not unpack ZIP members, create a
checksum manifest or upload the original.
