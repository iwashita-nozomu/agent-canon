<!--
@dependency-start
contract reference
responsibility Documents native dependency graph inputs, bundles, and output projections.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/dependency_manifest_graph.rs renders native graph reports.
upstream implementation ../../tools/runtime/dispatch/agent-canon/src/template_bundle.rs exposes committed tree entries for repository structure.
upstream design ../design/dependency-manifest-design.md defines dependency manifest semantics.
upstream design ../structured-analysis/graph-dsl.md defines shared graph storage and projection contract.
upstream design ../prose-reasoning-graph/dsl-spec.md defines prose graph adapter vocabulary when dependency graph views are embedded in prose workflows.
downstream implementation ../../tests/agent_tools/test_render_dependency_manifest_graph.py tests renderer behavior.
@dependency-end
-->

# render-dependency-manifest-graph

Use this tool when a review needs a repo-local dependency-manifest graph artifact.

## Reader Map

This renderer assembles [dependency-manifest](../design/dependency-manifest-design.md) TSV and the selected committed tree into a bundle or named projections. It does not revalidate a provided TSV.

## Default Bundle Commands

```bash
tools/bin/agent-canon render-dependency-manifest-graph \
  --root . --scope full --bundle-dir reports/dependency-graph --format json
```

Select `--scope changed` to limit generated dependency rows.

## Scope and Input

`--source-revision` defaults to `HEAD`; the renderer calls native committed-tree via `AGENT_CANON_CLI` or installed `agent-canon`. The whole committed tree is read locally even with changed dependency scope; no fetch. The default checker uses `--root --graph-tsv --cycle-report-only` and adds `--changed` when requested. If supplying `--graph-tsv`, do not filter it again; manifest checker status is `not_run`. Record provenance and SHA-256 without evidence-count caps.

## Graph Abort Semantics

A nonzero checker forwards status/output; malformed or missing TSV also aborts before outputs. Renderer topology observations do not determine checker pass/fail.

## Graph IR Evidence Contract

Each nonempty TSV row retains direction, kind, endpoints and source locators in Graph IR. Prose summaries cannot add dependency rows. Full tracked paths yield `artifact` nodes and inferred directory `contains` edges, independent of TSV and orphan/cycle/broken-target findings. Symlinks/gitlinks are leaves with Git mode/type/object ID and revision, never followed. Exclude untracked paths from the Git-tree structure but retain TSV endpoints and findings. Record commit in the source envelope, Git-tree document and node payloads.

## Bundle Outputs

`--bundle-dir` publishes `dependency_graph.{tsv,ir.json,md,dot,html}` and `manifest.json`, atomically by exclusive rename on Linux/Apple; other platforms return unsupported without overwrite. Selected paths must not already contain a bundle. Broken targets enter the manifest; `--fail-on-broken` writes selected outputs then fails.

## Named Output Projections

Omit `--bundle-dir` and select one or more of `--ir-out`, `--markdown-out`, `--dot-out`, `--html-out`. Only those outputs are rendered, through existing file-writing routes.

## Manifest / Artifact Contract

`agent_canon.dependency_graph_bundle.v1` manifest (UTF-8, LF, sorted indented JSON) fields: `schema`, `status`, `scope`, `source`, `checker`, `summary`, `artifacts`; successful generation gives `pass`. Artifacts record bundle-relative `path`, `media_type`, exact `bytes` and `sha256`. In `agent_canon.graph_ir.v2`, `documents` retains source projections, `metadata` producer/checker context, and `diagnostics` observations (separate `cycles.upstream` / `cycles.downstream`). `summary.nodes/edges` count dependency endpoints/rows; `trackedPaths/totalNodes/totalEdges` include the tree layer.

## Final-artifact readback order

Capture source TSV before any output or staging mutation; generated TSV uses system temp and both modes copy captured bytes exactly. Derive containment with provenance, finish syntax/layout writes, read back final files, then verify paths, syntax, labels, endpoints, provenance and artifact descriptors. Formatting cannot relabel, remove or aggregate source identities.

## HTML Behavior

The offline self-contained HTML embeds complete SVG, node/edge and directory/containment tables, plus IR JSON for inspection/filtering. Identities, full paths, endpoints and kinds agree across channels. Reject resources in HTML attributes, CSS `url()` / `@import`, or executable JS network/import calls; mere URL strings in data/labels/comments are not resources. No browser/package/network/DOM shim for readback. Match keyboard and pointer activation/focus; `buildAdjacency`, `graphNeighborhood` and `visibleModel` are pure and uncapped, tested with Node VM over query/focus/depth/direction/kind.

## CLI and Reference

```bash
tools/bin/agent-canon render-dependency-manifest-graph \
  --root . \
  --source-revision HEAD \
  --ir-out reports/dependency_graph.ir.json \
  --markdown-out reports/dependency_graph.md \
  --dot-out reports/dependency_graph.dot \
  --html-out reports/dependency_graph.html
```
