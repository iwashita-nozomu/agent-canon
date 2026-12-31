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

This is a shared vocabulary for describing graph-shaped evidence when a user
explicitly requests a structured representation. It is not an installed
storage, query, or validation service. Domain owners retain the meaning and
acceptance criteria of their graphs.

## Reader Map

Use the object names and fields below as a compact description of sources,
nodes, edges, and derived views. For a prose diagram, the
[prose profile](../prose-reasoning-graph/dsl-spec.md) defines the relevant
relations. Dependency manifests keep their semantics in
[Dependency Manifest Design](../design/dependency-manifest-design.md).

## Core Object Contract

Every node and edge has a `layer` and `kind`. The domain owner defines their
meaning. `payload_json` preserves adapter-specific source locations, evidence,
and provenance.

### Source Record

`id`, `path`, `title`, `kind`, and `created_at` identify the source material
used by an explicitly requested representation.

### Node Record

`id`, `document_id`, `layer`, `kind`, `label`, `text`, `source_start`,
`source_end`, `confidence`, and `payload_json` describe an entity. Source spans
use character offsets. Generated or adapter nodes may use zero offsets and
record their basis in `payload_json`.

### Edge Record

`id`, `layer`, `kind`, `from_node_id`, `to_node_id`, `order_kind`,
`confidence`, optional `evidence_node_id`, and `payload_json` describe a
directed relation. Relation semantics remain adapter-owned.

### Diagnostic Or Check Record

`id`, `layer`, `target_node_id`, `target_edge_id`, `severity`, `rule`,
`message`, and `suggested_action_json` describe a finding when an adapter
produces one. Empty target ids mean that the finding is not attached to that
object family.

### Projection View

A derived view records its profile, role, ordered member node and edge ids,
inference basis, and authority boundary. It is output derived from source facts
and does not replace them.

### Operation Or Judgement

An optional candidate operation or judgement records its kind, target ids,
source, and `payload_json`. It describes a proposal and does not mutate source.

## Layer Registry

The shared prose vocabulary includes `source`, `form`, `concept`, `discourse`,
`argument`, `evidence`, `presentation`, `projection`, `diagnostics`, and
`edit-operation`. The dependency adapter uses `deps`. A domain may document an
adapter namespace when its records need other layer names.

## Adapter Map

| Surface | Owner |
| --- | --- |
| Prose graph and Mermaid diagram | [Prose Reasoning Graph](../prose-reasoning-graph/dsl-spec.md) |
| Dependency declarations and source review | [Dependency Manifest Design](../design/dependency-manifest-design.md) |

## Validation Contract

There is no shared graph checker. Each adapter validates its own source facts
and findings. A diagram or record shape does not establish correctness,
citation support, proof status, runtime behavior, or PR readiness.

## Extension Rule

Use existing fields for rendering details and adapter-specific data. Add a
shared layer only when more than one live adapter needs the same meaning.
Define new semantics and validation with the domain owner.
