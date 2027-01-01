<!--
@dependency-start
contract reference
responsibility Defines optional prose-graph vocabulary and Mermaid presentation guidance.
upstream design README.md Prose Reasoning Graph directory index
upstream design ../structured-analysis/graph-dsl.md shared record vocabulary
downstream design ../../agents/skills/prose-reasoning-graph.md review and diagram workflow
downstream implementation ../../.codex/personal/skills/prose-reasoning-graph/SKILL.md runtime skill entrypoint
@dependency-end
-->

# Prose Reasoning Graph DSL Specification

A [prose graph](../../agents/skills/prose-reasoning-graph.md) links claims to source passages and evidence.
The [core vocabulary](../structured-analysis/graph-dsl.md#core-object-contract) describes the record fields.
Use the source passages to establish the direction and meaning of each link.

## Mermaid display

```mermaid
flowchart LR
  s1["Sentence stating the claim"]
  claim["Claim"]
  evidence["Cited evidence passage"]
  s1 -->|stated_in| claim
  evidence -->|supports| claim
```

## Anchors and identifiers

`source:document` identifies the document. Number sections, paragraphs, sentences and elementary discourse units
in source order as `section:<n>`, `p:<n>`, `s:<n>` and `edu:<n>`.
Anchor metadata in `payload_json` uses `span_kind`, `source_locator` and `segmentation_basis`.

| Layer | Identifier or use |
| --- | --- |
| `source`, `form` | Document identity and text spans |
| `concept`, `phase` | `concept:<n>`, `phase:<n>` for concepts and rhetorical moves |
| `discourse`, `presentation` | Relationships and reading order |
| `argument`, `evidence` | `claim:<n>`, `evidence:<n>` |
| `experiment` | `experiment:<kind>:<n>` |
| `diagnostics`, `edit-operation` | `diag:<rule>:<target>`, `op:<kind>:<targets>` |
| `explanation`, `projection` | `explanation:summary`, `projection:profile`, `view:<profile>:<n>` |

## Relation kinds

Label an edge by the relationship it expresses. Inferred links can carry their basis and confidence.

| Relationship | Labels |
| --- | --- |
| Structure and reading order | `contains`, `precedes`, `has_feature` |
| Concepts and rhetorical moves | `related_to`, `realizes_move` |
| Premise and conclusion | `requires`, `concludes`, `causes` |
| Scope and detail | `refines`, `generalizes`, `elaborates`, `exemplifies`, `contrasts`, `limits` |
| Claim and evidence | `stated_in`, `supports` |

## Projection and ordering

A view can focus on `writing`, `logic`, `experiment`, `report`, `academic`, `paper`, or combine selected questions with `all`.
A `precedes` edge uses `order_kind=hard_before` for a required order, `adjacency_preferred` for proximity or `none` otherwise.
Use source order for ties. A cycle calls for reviewing the proposed ordering.

Presentation features suggest a form. For example, `parallel_sibling_set` fits a bulleted list,
`dependency_sequence` an ordered list, `aligned_attribute_set` a table,
`relational_topology` a figure and `formal_constraint` an equation.
