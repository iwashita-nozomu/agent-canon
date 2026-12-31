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

The [catalog](../../tools/catalog.yaml) lists commands and [tool-docs.toml](tool-docs.toml) maps them to guides.
Use the [installed CLI](../../README.md#native-cli-distribution) for AgentCanon commands.
Keep output in the authorized runtime or the destination selected by the user.

## Guides by task

| Reader task | Guides |
| --- | --- |
| Select a task route or inspect the CLI | [Task routing](route.md), [AgentCanon CLI and docs formatting](agent-canon.md) |
| Export bounded Codex runtime summaries | [Codex runtime summary export](codex_runtime_summary.md), [Runtime Log Archive](../runtime/runtime-log-archive.md) |
| Diagnose selected agent trace steps | [Runtime Log Archive](../runtime/runtime-log-archive.md) |
| Search and inspect source | [Repository search](search-coordination.md) |
| Plan dependency or repository changes | [SCIP code impact](scip_index.md), [Dependency changes](../rule/dependency-module-changes.md), [Standard Git checkouts](../rule/repository-topic-clone.md) |
| Inspect repository structure and design evidence | [Repository structure](repo_structure_contract.md), [Semantic responsibility contracts](semantic_responsibility.md) |
| Review object contracts | [OOP design](../../agents/skills/oop-type-design.md), [Object-oriented design policy](../conventions/object-oriented-design.md) |
| Read or visualize documents | [Local DOCX reading](#read-docx-locally), [Dependency graph rendering](render_dependency_manifest_graph.md) |
| Plan and check formal proofs | [Formal proof](formal_proof.md), [Lean capabilities](lean_capability_matrix.md) |
| Verify alignment of source and proof traces | [Proof trace alignment](check_proof_trace_alignment.md) |
| Publish changes and share artifacts | [GitHub publication](../../agents/internal-routines/github-connected-work.md), [Wiki publication](../../agents/skills/wiki-publication.md), [HTML artifact access](html_artifact_access.md) |
| Maintain the native CLI release workflow | [Native CLI release workflow](../../tools/README.md#native-cli-release-workflow) |
| Compose or export consumer instructions | [Entrypoint composition](entrypoint_composer.md), [Static seed export](export_static_seed.md) |
| Maintain tool dependencies and imports | [Dependency and license inventory](dependency-tools-and-licenses.md), [Repository-local imports](repo-local-tool-imports.md) |

## Source comparison

Use `git diff --stat BASE HEAD -- src` for the source delta.
`git archive --format=tar REV -- src | gzip -n -6 | wc -c` measures compressed archive bytes.
Compare the same paths and tools at both revisions.

## Read DOCX locally

Use Word or LibreOffice for layout and editable equations. Pandoc can provide a local reading copy.

```bash
pandoc --from=docx --to=gfm --wrap=none ./document.docx
```
