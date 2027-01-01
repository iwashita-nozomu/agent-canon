<!--
@dependency-start
contract design
responsibility Defines a compact record vocabulary for explicitly requested graph representations.
upstream design ../design/dependency-manifest-design.md dependency graph semantics
downstream design ../prose-reasoning-graph/README.md prose representation route
downstream design ../prose-reasoning-graph/dsl-spec.md prose vocabulary and Mermaid use
@dependency-end
-->

# Graph DSL Core

A structured graph represents relationships in a source. Use the [prose vocabulary](../prose-reasoning-graph/dsl-spec.md)
for arguments and the [dependency vocabulary](../design/dependency-manifest-design.md) for prerequisites.

## Core Object Contract

A node or edge has an `id`, a `layer` and a `kind`. The layer determines the meaning of the relation.
`payload_json` carries details specific to the source or adapter.

| Record | Meaning and fields |
| --- | --- |
| Source | `id`, `path`, `title`, `kind` and `created_at` identify the source. |
| Node | `document_id`, `label`, `text`, `source_start`, `source_end`, `confidence`. Spans use character offsets. |
| Edge | `from_node_id` and `to_node_id` define direction. `order_kind`, `confidence` and `evidence_node_id` qualify the relation. |
| Diagnostic | `id`, `layer`, `target_node_id`, `target_edge_id`, `severity`, `rule`, `message`, `suggested_action_json`. |
| Projection | A view of selected node and edge IDs in order, with the profile, role and basis for the selection. |
| Operation or judgement | A proposal linked to target IDs, its source and the intended change. |

Generated nodes can use zero offsets with their basis in `payload_json`.
An empty target ID leaves a diagnostic unattached to that object family.
The `deps` layer uses source declarations. Each adapter validates the evidence it represents.
