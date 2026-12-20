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

Use the [runtime execution planes](../../tools/README.md#execution-planes) and [artifact boundary](../../tools/README.md#artifact-and-archive-route); project builds, tests, GPU, and dependencies remain project-owned.

## Public command routes

Use [typed tools and caller commands](../../agents/canonical/CLI_ENTRYPOINTS.md#tool-commands), [Codex](../../agents/canonical/CLI_ENTRYPOINTS.md#task-and-codex-routes), and [eval](../../agents/canonical/CLI_ENTRYPOINTS.md#evaluation-and-archive). No vendor, source projection, flat global Python tool, Host Cargo fallback or `tools/agent-canon` alias.

For size compare `git diff --stat BASE HEAD -- src`, or `git archive --format=tar REV -- src | gzip -n -6 | wc -c` with matched paths/tools for archive bytes, not a quality score.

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
| Extract, analyze, or visualize documents | [DOCX extraction](extract_docx.md), [Dependency graph rendering](render_dependency_manifest_graph.md) |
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

Use [selected owner checks](../../tools/README.md#validation) and [exact bootstrap readback](../runtime/bootstrap-runtime.md#installation-diagnostics). Catalog and convention checks apply to their changed contracts; never use broad Docker cleanup.
